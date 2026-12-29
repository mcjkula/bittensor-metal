//! The prime fields of BLS12-381.
//!
//! The base field Fp encodes its elements as 48 big-endian bytes, and the
//! scalar field Fr as 32 little-endian bytes. Both hold their elements in
//! Montgomery form.

use core::cmp::Ordering;
use core::error::Error;
use core::fmt;

use bittensor_timing::{Choice, DataIndependentTiming};
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

use crate::bls12_381::field::montgomery::Limbs;
use crate::bls12_381::field::reduction::ReductionScratch;
use crate::bls12_381::jacobian::{
    Arithmetic, Coordinate, PublicField, SecretField, TimingArithmetic,
};
use crate::wipe;

mod chain;
mod fr;
pub(crate) mod montgomery;
pub(crate) mod product;
pub mod reduction;
mod safegcd;

/// Bytes of an encoded element of Fp.
pub const FP_BYTES: usize = 48;

/// Bytes of an encoded element of Fr.
pub const FR_BYTES: usize = 32;

/// Limbs of an element of Fp.
pub const FP_LIMBS: usize = FP_BYTES / size_of::<u64>();

/// Limbs of an element of Fr.
pub const FR_LIMBS: usize = FR_BYTES / size_of::<u64>();

/// Elements of the scratch of a secret inversion in Fp: its input and the fifteen powers it keeps.
pub const CHAIN_LEN: usize = 16;

/// The BLS12-381 curve seed |x|; both moduli and the pairing exponent derive from it.
pub const CURVE_PARAMETER: u64 = 0xD201_0000_0001_0000;

/// The canonical one, whose product with an element leaves Montgomery form.
const FP_CANONICAL_ONE: [u64; FP_LIMBS] = [1, 0, 0, 0, 0, 0];

/// The canonical limbs of `(p - 1) / 2`, computed from `p >> 1` (valid since `p` is odd).
const FP_HALF_MODULUS_CANONICAL: [u64; FP_LIMBS] = {
    let [p0, p1, p2, p3, p4, p5] = *montgomery::FP_MODULUS.limbs();
    [
        (p0 >> 1_u32) | (p1 << 63_u32),
        (p1 >> 1_u32) | (p2 << 63_u32),
        (p2 >> 1_u32) | (p3 << 63_u32),
        (p3 >> 1_u32) | (p4 << 63_u32),
        (p4 >> 1_u32) | (p5 << 63_u32),
        p5 >> 1_u32,
    ]
};

/// The canonical one of Fr.
const FR_CANONICAL_ONE: [u64; FR_LIMBS] = [1, 0, 0, 0];

/// r - 2, the exponent of the inverse in Fr.
const FR_INVERSE_EXPONENT: [u64; FR_LIMBS] =
    [0xFFFF_FFFE_FFFF_FFFF, 0x53BD_A402_FFFE_5BFE, 0x3339_D808_09A1_D805, 0x73ED_A753_299D_7D48];

/// Why bytes do not decode to a field element.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    /// The input is not as long as an encoded element.
    InvalidLength,
    /// The integer is not below the modulus.
    NonCanonical,
}

impl fmt::Display for DecodeError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidLength => "BLS12-381 field encoding has invalid length",
            Self::NonCanonical => "BLS12-381 field encoding is not below the modulus",
        })
    }
}

impl Error for DecodeError {}

/// Why limbs do not form a field element.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FromLimbsError {
    /// The integer is not below the modulus.
    NonCanonical,
}

impl fmt::Display for FromLimbsError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::NonCanonical => "BLS12-381 field limbs are not below the modulus",
        })
    }
}

impl Error for FromLimbsError {}

/// Why an integer is not reduced.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReduceError {
    /// The integer is longer than 64 bytes.
    TooLong,
}

impl fmt::Display for ReduceError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::TooLong => "BLS12-381 wide reduction input exceeds 64 bytes",
        })
    }
}

impl Error for ReduceError {}

/// Why an element has no inverse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InverseError {
    /// The element is zero.
    NotInvertible,
}

impl fmt::Display for InverseError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::NotInvertible => "BLS12-381 zero field element is not invertible",
        })
    }
}

impl Error for InverseError {}

/// Why an element has no square root.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SqrtError {
    /// The element is not a square.
    NoSquareRoot,
}

impl fmt::Display for SqrtError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::NoSquareRoot => "BLS12-381 field element has no square root",
        })
    }
}

impl Error for SqrtError {}

/// An element of the base field Fp, in Montgomery form.
#[derive(Debug, Clone, Copy)]
pub struct Fp {
    /// The limbs of the Montgomery form, little-endian, reduced below p.
    limbs: [u64; FP_LIMBS],
}

/// An element of the scalar field Fr, in Montgomery form.
#[derive(Debug, Clone, Copy)]
pub struct Fr {
    /// The limbs of the Montgomery form, little-endian, reduced below r.
    limbs: [u64; FR_LIMBS],
}

/// The word of a secret inversion that says whether its input is zero.
#[clippy::has_significant_drop]
pub struct SecretScratch {
    /// 1 when the input is zero, and 0 otherwise.
    word: u64,
}

/// The scratch of a reduction into Fp.
pub type FpReductionScratch = ReductionScratch<FP_LIMBS>;

/// The scratch of a reduction into Fr.
pub type FrReductionScratch = ReductionScratch<FR_LIMBS>;

impl Fp {
    /// The element 4, which is the constant b of G1.
    pub const FOUR: Self = Self::from_montgomery(&[
        0xAA27_0000_000C_FFF3,
        0x53CC_0032_FC34_000A,
        0x478F_E97A_6B0A_807F,
        0xB1D3_7EBE_E6BA_24D7,
        0x8EC9_733B_BF78_AB2F,
        0x09D6_4551_3D83_DE7E,
    ]);
    /// The element (p - 1) / 2: an element is above it when its negation is below it.
    pub const HALF_MODULUS: Self = Self::from_montgomery(&[
        0xA1FA_FFFF_FFFE_5557,
        0x995B_FFF9_76A3_FFFE,
        0x03F4_1D24_D174_CEB4,
        0xF654_7998_C199_5DBD,
        0x778A_468F_507A_6034,
        0x0205_5993_1F7F_8103,
    ]);
    /// The multiplicative identity.
    pub const ONE: Self = Self { limbs: *montgomery::FP_MODULUS.one() };
    /// The inverse of 2.
    pub const TWO_INVERSE: Self = Self::from_montgomery(&[
        0x1804_0000_0001_5554,
        0x8550_0005_3AB0_0001,
        0x633C_B57C_253C_276F,
        0x6E22_D1EC_31EB_B502,
        0xD391_6126_F2D1_4CA2,
        0x17FB_B857_1A00_6596,
    ]);
    /// The additive identity.
    pub const ZERO: Self = Self { limbs: [0; FP_LIMBS] };

    /// Returns the element whose Montgomery form has the little-endian `limbs`, which are below p.
    pub(crate) const fn from_montgomery(limbs: &[u64; FP_LIMBS]) -> Self {
        Self { limbs: *limbs }
    }

    // laws: unverified -- compares and multiplies multi-limb Fp via slice iterators
    /// Returns the element of the integer whose little-endian limbs are `limbs`.
    pub fn try_from_limbs(limbs: &[u64; FP_LIMBS]) -> Result<Self, FromLimbsError> {
        if montgomery::compare(limbs, montgomery::FP_MODULUS.limbs()) != Ordering::Less {
            return Err(FromLimbsError::NonCanonical);
        }
        Ok(Self { limbs: product::mul(limbs, montgomery::FP_MODULUS.r2()) })
    }

    // laws: unverified -- decodes big-endian Fp bytes via slice array conversion
    /// Returns the element whose canonical big-endian encoding is `bytes`.
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        let encoded: &[u8; FP_BYTES] = bytes.as_array().ok_or(DecodeError::InvalidLength)?;
        let mut limbs = [0_u64; FP_LIMBS];
        let (words, _) = encoded.as_chunks::<{ size_of::<u64>() }>();
        // reason: the encoding holds one big-endian word per limb, the highest first.
        for (limb, word) in limbs.iter_mut().zip(words.iter().rev()) {
            *limb = u64::from_be_bytes(*word);
        }
        Self::try_from_limbs(&limbs)
            .map_err(|FromLimbsError::NonCanonical| DecodeError::NonCanonical)
    }

    // laws: unverified -- reduces wide bytes using foreign zeroize and timing crates
    /// Returns the element of the big-endian integer `bytes`, reduced modulo p.
    pub fn reduce_be(bytes: &[u8]) -> Result<Self, ReduceError> {
        let mut scratch = Zeroizing::new(FpReductionScratch::ZERO);
        let mut output = Self::ZERO;
        Self::reduce_be_into(bytes, &mut scratch, &mut output)?;
        Ok(output)
    }

    /// Returns the element of the 64-byte big-endian integer `bytes`, reduced modulo p.
    // reason: kept out of line as a barrier, as [`Fp::reduce_be_into`], so that no secret
    // arithmetic of the caller moves past the restoring of the timing mode.
    #[inline(never)]
    pub(crate) fn reduce_be_wide(bytes: &[u8; reduction::MAX_WIDE_BYTES]) -> Self {
        let mut scratch = Zeroizing::new(FpReductionScratch::ZERO);
        let _timing_guard = DataIndependentTiming::enable();
        Self { limbs: reduction::reduce_wide(bytes, &montgomery::FP_MODULUS, &mut scratch) }
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Writes the element of the secret big-endian integer `bytes`, reduced modulo p, into
    /// `output`. Nothing is written on failure.
    // reason: kept out of line as a barrier so that no secret arithmetic of the caller moves past
    // the restoring of the timing mode.
    #[inline(never)]
    pub fn reduce_be_into(
        bytes: &[u8],
        scratch: &mut FpReductionScratch,
        output: &mut Self,
    ) -> Result<(), ReduceError> {
        if bytes.len() > reduction::MAX_WIDE_BYTES {
            return Err(ReduceError::TooLong);
        }
        let _timing_guard = DataIndependentTiming::enable();
        output.limbs = reduction::reduce_wide(bytes, &montgomery::FP_MODULUS, scratch);
        Ok(())
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns the sum of the products `left[i] * right[i]`, reduced once at the end.
    /// Accepts at most eight terms (`T <= 8`).
    // reason: kept out of line as a barrier so that no secret arithmetic of the caller moves past
    // the restoring of the timing mode.
    #[inline(never)]
    #[must_use]
    pub fn sum_products<const T: usize>(left: &[&Self; T], right: &[&Self; T]) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        Self { limbs: product::sum_products(left, right) }
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns `selected` when the low bit of `on` is 1 and `other` when it is 0, with no branch.
    // reason: kept out of line as a barrier so that no secret arithmetic of the caller moves past
    // the restoring of the timing mode.
    #[inline(never)]
    #[must_use]
    pub fn select_secret(on: u64, selected: &Self, other: &Self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        Self::select_in_timing(on, selected, other)
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns the canonical big-endian encoding of the element.
    // reason: kept out of line as a barrier so that no secret arithmetic of the caller moves past
    // the restoring of the timing mode.
    #[inline(never)]
    #[must_use]
    pub fn encode(&self) -> [u8; FP_BYTES] {
        let _timing_guard = DataIndependentTiming::enable();
        self.encode_in_timing()
    }

    /// [`Fp::encode`] for a caller that holds the timing mode.
    pub(crate) fn encode_in_timing(&self) -> [u8; FP_BYTES] {
        let canonical = Zeroizing::new(Limbs::new(self.canonical()));
        let mut bytes = [0_u8; FP_BYTES];
        let (words, _) = bytes.as_chunks_mut::<{ size_of::<u64>() }>();
        // reason: the encoding holds one big-endian word per limb, the highest first.
        for (word, limb) in words.iter_mut().rev().zip(canonical.words()) {
            *word = limb.to_be_bytes();
        }
        bytes
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns 1 when the element is zero and 0 otherwise, without a branch.
    // reason: kept out of line as a barrier so that no secret arithmetic of the caller moves past
    // the restoring of the timing mode.
    #[inline(never)]
    #[must_use]
    pub fn zero_flag(&self) -> u64 {
        let _timing_guard = DataIndependentTiming::enable();
        self.zero_flag_in_timing()
    }

    // laws: unverified -- converts Montgomery limbs via multi-limb product loop
    /// Returns whether the canonical integer of the element is odd: the `sgn0` of RFC 9380.
    #[must_use]
    pub fn is_odd(&self) -> bool {
        let canonical = Zeroizing::new(Limbs::new(self.canonical()));
        (canonical.words()[0] & 1) == 1
    }

    /// [`Fp::neg`] for a caller that holds the timing mode.
    pub(crate) fn neg_in_timing(&self) -> Self {
        Self { limbs: montgomery::sub(&[0; FP_LIMBS], &self.limbs, &montgomery::FP_MODULUS) }
    }

    /// Returns `self / 2` in constant time, for a caller that holds the timing mode.
    pub(crate) fn div2_in_timing(&self) -> Self {
        Self { limbs: montgomery::div2_fp(&self.limbs) }
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns the inverse of a secret element via constant-time Bernstein-Yang `safegcd`.
    // reason: kept out of line as a barrier so that no secret arithmetic of the caller moves past
    // the restoring of the timing mode.
    #[inline(never)]
    pub fn inverse_secret(&self, scratch: &mut SecretScratch) -> Result<Self, InverseError> {
        let _timing_guard = DataIndependentTiming::enable();
        self.inverse_in_timing(scratch)
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns `self^((p - 3) / 4)`, the exponent of the square root of RFC 9380 for G1.
    // reason: kept out of line as a barrier so that no secret arithmetic of the caller moves past
    // the restoring of the timing mode.
    #[inline(never)]
    #[must_use]
    pub fn pow_pm3_div4(&self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        self.pow_pm3_div4_in_timing()
    }

    /// [`Fp::pow_pm3_div4`] for a caller that holds the timing mode.
    pub(crate) fn pow_pm3_div4_in_timing(&self) -> Self {
        let mut values = [Self::ZERO; CHAIN_LEN];
        chain::pm3_div4(self, values.each_mut())
    }

    // laws: unverified -- converts Montgomery limbs via multi-limb product loop
    /// Returns the order of the canonical integers of two elements.
    #[must_use]
    pub fn compare(&self, other: &Self) -> Ordering {
        let left = Zeroizing::new(Limbs::new(self.canonical()));
        let right = Zeroizing::new(Limbs::new(other.canonical()));
        montgomery::compare(left.words(), right.words())
    }

    // laws: unverified -- converts Montgomery limbs via multi-limb product loop
    /// Returns whether the element is above (p - 1) / 2: the sign arkworks writes in a
    /// compressed point.
    #[must_use]
    pub fn ark_sort(&self) -> bool {
        let canonical = Zeroizing::new(Limbs::new(self.canonical()));
        montgomery::compare(canonical.words(), &FP_HALF_MODULUS_CANONICAL) == Ordering::Greater
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns a square root of the element.
    // reason: kept out of line as a barrier so that no secret arithmetic of the caller moves past
    // the restoring of the timing mode.
    #[inline(never)]
    pub fn sqrt(&self) -> Result<Self, SqrtError> {
        let _timing_guard = DataIndependentTiming::enable();
        let root = self.mul_in_timing(&self.pow_pm3_div4_in_timing());
        if !root.square_in_timing().eql(self) {
            return Err(SqrtError::NoSquareRoot);
        }
        Ok(root)
    }

    /// Returns the limbs of the Montgomery form.
    pub(crate) const fn montgomery_limbs(&self) -> &[u64; FP_LIMBS] {
        &self.limbs
    }

    /// Returns the canonical limbs of the element.
    fn canonical(&self) -> [u64; FP_LIMBS] {
        product::mul(&self.limbs, &FP_CANONICAL_ONE)
    }
}

impl Coordinate for Fp {}

impl Arithmetic for Fp {
    const ZERO: Self = Self::ZERO;

    const ONE: Self = Self::ONE;

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns `self + other`.
    // reason: kept out of line as a barrier so that no secret arithmetic of the caller moves past
    // the restoring of the timing mode.
    #[inline(never)]
    fn add(&self, other: &Self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        self.add_in_timing(other)
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns `self - other`.
    // reason: kept out of line as a barrier so that no secret arithmetic of the caller moves past
    // the restoring of the timing mode.
    #[inline(never)]
    fn sub(&self, other: &Self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        self.sub_in_timing(other)
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns `-self`.
    // reason: kept out of line as a barrier so that no secret arithmetic of the caller moves past
    // the restoring of the timing mode.
    #[inline(never)]
    fn neg(&self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        self.neg_in_timing()
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns `self * other`.
    // reason: kept out of line as a barrier so that no secret arithmetic of the caller moves past
    // the restoring of the timing mode.
    #[inline(never)]
    fn mul(&self, other: &Self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        self.mul_in_timing(other)
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns `self^2`.
    // reason: kept out of line as a barrier so that no secret arithmetic of the caller moves past
    // the restoring of the timing mode.
    #[inline(never)]
    fn square(&self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        self.square_in_timing()
    }
}

impl PublicField for Fp {
    // laws: unverified -- compares multi-limb Montgomery arrays via slice iterators
    /// Returns whether two elements are equal, after reading every limb of both.
    fn eql(&self, other: &Self) -> bool {
        montgomery::equal_flag(&self.limbs, &other.limbs) == 1
    }

    // laws: unverified -- delegates to bittensor_timing data-independent timing barrier
    /// Returns whether the element is zero.
    fn is_zero(&self) -> bool {
        self.zero_flag() != 0
    }

    // laws: unverified -- runs Bernstein-Yang safegcd inversion and timing barrier
    /// Returns the inverse of a public element.
    fn inverse(&self) -> Result<Self, InverseError> {
        if self.is_zero() {
            return Err(InverseError::NotInvertible);
        }
        Ok(Self { limbs: safegcd::invert_fp(&self.limbs) })
    }

    // laws: unverified -- selects limbs using foreign bittensor_timing Choice
    /// Returns `selected` when `choice` is 1 and `other` when it is 0, with no branch.
    fn select(choice: Choice, selected: &Self, other: &Self) -> Self {
        Self { limbs: bittensor_timing::select(selected.limbs, other.limbs, choice) }
    }
}

impl TimingArithmetic for Fp {
    // laws: unverified -- adds multi-limb Montgomery arrays via slice iterators
    /// [`Fp::add`] for a caller that holds the timing mode.
    fn add_in_timing(&self, other: &Self) -> Self {
        Self { limbs: montgomery::add(&self.limbs, &other.limbs, &montgomery::FP_MODULUS) }
    }

    // laws: unverified -- subtracts multi-limb Montgomery arrays via slice iterators
    /// [`Fp::sub`] for a caller that holds the timing mode.
    fn sub_in_timing(&self, other: &Self) -> Self {
        Self { limbs: montgomery::sub(&self.limbs, &other.limbs, &montgomery::FP_MODULUS) }
    }

    // laws: unverified -- multiplies multi-limb Montgomery arrays via CIOS loops
    /// [`Fp::mul`] for a caller that holds the timing mode.
    fn mul_in_timing(&self, other: &Self) -> Self {
        Self { limbs: product::mul(&self.limbs, &other.limbs) }
    }

    // laws: unverified -- squares multi-limb Montgomery arrays via CIOS loops
    /// [`Fp::square`] for a caller that holds the timing mode.
    fn square_in_timing(&self) -> Self {
        Self { limbs: product::square(&self.limbs) }
    }

    // laws: unverified -- adds multi-limb Montgomery arrays via slice iterators
    /// Writes `12 * value` (`3 * b` for G1 where `b = 4`) into `out`, for a caller holding DIT.
    fn mul_by_3b_into_in_timing(value: &Self, output: &mut Self) {
        let doubled = value.add_in_timing(value);
        let four = doubled.add_in_timing(&doubled);
        let eight = four.add_in_timing(&four);
        *output = eight.add_in_timing(&four);
    }
}

impl SecretField for Fp {
    type SecretScratch = SecretScratch;

    const SCRATCH_ZERO: SecretScratch = SecretScratch::ZERO;

    // laws: unverified -- scans multi-limb Montgomery array via slice iterator
    /// [`Fp::zero_flag`] for a caller that holds the timing mode.
    fn zero_flag_in_timing(&self) -> u64 {
        montgomery::zero_flag(&self.limbs)
    }

    // laws: unverified -- selects limbs using foreign bittensor_timing Choice
    /// [`Fp::select_secret`] for a caller that holds the timing mode.
    fn select_in_timing(on: u64, selected: &Self, other: &Self) -> Self {
        let choice = Choice::from_low_bit(montgomery::low_byte(on));
        Self { limbs: bittensor_timing::select(selected.limbs, other.limbs, choice) }
    }

    // laws: unverified -- masks multi-limb Montgomery array via slice iterators
    /// [`SecretField::select_assign_mask_in_timing`] over the limbs.
    fn select_assign_mask_in_timing(&mut self, mask: u64, selected: &Self) {
        // reason: both arrays hold `FP_LIMBS` limbs by their types.
        for (word, &selected_word) in self.limbs.iter_mut().zip(&selected.limbs) {
            *word ^= mask & (*word ^ selected_word);
        }
    }

    // laws: unverified -- builds mask behind foreign bittensor_timing opaque barrier
    /// [`SecretField::select_assign_in_timing`] over the limbs.
    fn select_assign_in_timing(&mut self, on: u64, selected: &Self) {
        self.select_assign_mask_in_timing(montgomery::select_mask(on), selected);
    }

    // laws: unverified -- runs Bernstein-Yang safegcd inversion over multi-limb arrays
    /// [`Fp::inverse_secret`] for a caller that holds the timing mode, via constant-time
    /// Bernstein-Yang `safegcd`.
    fn inverse_direct_in_timing(&self, scratch: &mut SecretScratch) -> Result<Self, InverseError> {
        scratch.word = self.zero_flag_in_timing();
        let nonzero = validate_nonzero(self, scratch.word)?;
        Ok(Self { limbs: safegcd::invert_fp(&nonzero.limbs) })
    }
}

impl Zeroize for Fp {
    // laws: unverified -- wipes Fp limbs through foreign zeroize crate
    fn zeroize(&mut self) {
        wipe::words(&mut self.limbs);
    }
}

impl SecretScratch {
    /// Scratch of zeros.
    pub const ZERO: Self = Self { word: 0 };
}

impl Zeroize for SecretScratch {
    // laws: unverified -- wipes secret inversion flag through foreign zeroize crate
    fn zeroize(&mut self) {
        self.word.zeroize();
    }
}

impl Drop for SecretScratch {
    // laws: unverified -- wipes secret inversion flag on drop via zeroize
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl ZeroizeOnDrop for SecretScratch {}

impl fmt::Debug for SecretScratch {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecretScratch(<redacted>)")
    }
}

/// Returns the canonical limbs as 32 little-endian bytes.
fn le_bytes(limbs: &[u64; FR_LIMBS]) -> [u8; FR_BYTES] {
    let mut bytes = [0_u8; FR_BYTES];
    let (words, _) = bytes.as_chunks_mut::<{ size_of::<u64>() }>();
    // reason: the encoding holds one little-endian word per limb, the lowest first.
    for (word, limb) in words.iter_mut().zip(limbs) {
        *word = limb.to_le_bytes();
    }
    bytes
}

/// Returns `element` when the zero flag of its secret inversion is clear.
// reason: kept out of line so that the flag is read from memory after the barrier, once its
// computation is complete.
#[inline(never)]
fn validate_nonzero(element: &Fp, is_zero: u64) -> Result<Fp, InverseError> {
    if bittensor_timing::opaque_u64(is_zero) != 0 {
        return Err(InverseError::NotInvertible);
    }
    Ok(*element)
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::format;

    use super::*;
    use crate::bls12_381::field::montgomery::tests::Big;

    /// The patterns of the inputs of the reduction tests.
    const PATTERNS: [u8; 2] = [0xFF, 0x81];

    /// Returns the integer of the big-endian `bytes`.
    fn integer_be(bytes: &[u8]) -> Big {
        let radix = montgomery::tests::big(&[0x100]);
        let mut value = montgomery::tests::big(&[]);
        for byte in bytes {
            value = montgomery::tests::add_big(
                &montgomery::tests::mul_big(&value, &radix),
                &montgomery::tests::big(&[u64::from(*byte)]),
            );
        }
        value
    }

    /// Returns the element of Fp of the integer `value`.
    fn fp_of(value: &Big) -> Fp {
        Fp::try_from_limbs(&montgomery::tests::narrow::<FP_LIMBS>(value)).unwrap()
    }

    /// Returns the big-endian encoding of the integer of `limbs`.
    fn fp_bytes(limbs: &[u64; FP_LIMBS]) -> [u8; FP_BYTES] {
        let mut bytes = [0; FP_BYTES];
        let (words, _) = bytes.as_chunks_mut::<8>();
        // reason: the encoding holds one word per limb, `FP_LIMBS` of each.
        for (word, limb) in words.iter_mut().rev().zip(limbs) {
            *word = limb.to_be_bytes();
        }
        bytes
    }

    /// Returns the little-endian encoding of the integer of `limbs`.
    fn fr_bytes(limbs: &[u64; FR_LIMBS]) -> [u8; FR_BYTES] {
        let mut bytes = [0; FR_BYTES];
        let (words, _) = bytes.as_chunks_mut::<8>();
        // reason: the encoding holds one word per limb, `FR_LIMBS` of each.
        for (word, limb) in words.iter_mut().zip(limbs) {
            *word = limb.to_le_bytes();
        }
        bytes
    }

    /// The modulus of Fp.
    fn fp_modulus() -> Big {
        montgomery::tests::big(montgomery::FP_MODULUS.limbs())
    }

    /// The modulus of Fr.
    fn fr_modulus() -> Big {
        montgomery::tests::big(montgomery::FR_MODULUS.limbs())
    }

    #[test]
    fn the_scalar_modulus_is_the_order_polynomial_of_the_curve_parameter() {
        let seed = montgomery::tests::big(&[CURVE_PARAMETER]);
        let seed_squared = montgomery::tests::mul_big(&seed, &seed);
        let fourth_power = montgomery::tests::mul_big(&seed_squared, &seed_squared);
        let order = montgomery::tests::add_big(
            &montgomery::tests::sub_big(&fourth_power, &seed_squared),
            &montgomery::tests::big(&[1]),
        );
        assert_eq!(montgomery::tests::narrow::<FR_LIMBS>(&order), *montgomery::FR_MODULUS.limbs());
    }

    #[test]
    fn the_base_modulus_is_the_prime_polynomial_of_the_curve_parameter() {
        let seed = montgomery::tests::big(&[CURVE_PARAMETER]);
        let seed_squared = montgomery::tests::mul_big(&seed, &seed);
        let fourth_power = montgomery::tests::mul_big(&seed_squared, &seed_squared);
        let order = montgomery::tests::add_big(
            &montgomery::tests::sub_big(&fourth_power, &seed_squared),
            &montgomery::tests::big(&[1]),
        );
        let seed_plus_one = montgomery::tests::add_big(&seed, &montgomery::tests::big(&[1]));
        let product = montgomery::tests::mul_big(
            &montgomery::tests::mul_big(&seed_plus_one, &seed_plus_one),
            &order,
        );
        let (third, remainder) = montgomery::tests::div_small(&product, 3);
        assert_eq!(remainder, 0);
        assert_eq!(
            montgomery::tests::narrow::<FP_LIMBS>(&montgomery::tests::sub_big(&third, &seed)),
            *montgomery::FP_MODULUS.limbs()
        );
    }

    #[test]
    fn the_exponents_derive_from_the_moduli() {
        let two = montgomery::tests::big(&[2]);
        assert_eq!(
            FR_INVERSE_EXPONENT,
            montgomery::tests::narrow::<FR_LIMBS>(&montgomery::tests::sub_big(&fr_modulus(), &two))
        );
    }

    #[test]
    fn the_named_elements_of_fp_are_their_integers() {
        let (half_below, _) = montgomery::tests::div_small(
            &montgomery::tests::sub_big(&fp_modulus(), &montgomery::tests::big(&[1])),
            2,
        );
        let (half_above, _) = montgomery::tests::div_small(
            &montgomery::tests::add_big(&fp_modulus(), &montgomery::tests::big(&[1])),
            2,
        );
        assert_eq!(Fp::ONE.limbs, fp_of(&montgomery::tests::big(&[1])).limbs);
        assert_eq!(Fp::FOUR.limbs, fp_of(&montgomery::tests::big(&[4])).limbs);
        assert_eq!(Fp::HALF_MODULUS.limbs, fp_of(&half_below).limbs);
        assert_eq!(FP_HALF_MODULUS_CANONICAL, montgomery::tests::narrow::<FP_LIMBS>(&half_below));
        assert_eq!(Fp::TWO_INVERSE.limbs, fp_of(&half_above).limbs);
        assert!(Fp::TWO_INVERSE.add(&Fp::TWO_INVERSE).eql(&Fp::ONE));
    }

    #[test]
    fn the_one_of_fr_is_its_integer() {
        assert_eq!(Fr::ONE.limbs, Fr::try_from_limbs(&[1, 0, 0, 0]).unwrap().limbs);
    }

    #[test]
    fn wide_reduction_into_fp_matches_the_integer_remainder_at_every_length() {
        let mut scratch = FpReductionScratch::ZERO;
        for pattern in PATTERNS {
            for length in 0..=reduction::MAX_WIDE_BYTES {
                let input = &[pattern; reduction::MAX_WIDE_BYTES][..length];
                let expected = montgomery::tests::rem_big(&integer_be(input), &fp_modulus());
                let mut output = Fp::ZERO;
                Fp::reduce_be_into(input, &mut scratch, &mut output).unwrap();
                assert_eq!(
                    output.encode(),
                    fp_bytes(&montgomery::tests::narrow(&expected)),
                    "{pattern} {length}"
                );
            }
        }
    }

    #[test]
    fn wide_reduction_into_fr_matches_the_integer_remainder_at_every_length() {
        let mut scratch = FrReductionScratch::ZERO;
        for pattern in PATTERNS {
            for length in 0..=reduction::MAX_WIDE_BYTES {
                let input = &[pattern; reduction::MAX_WIDE_BYTES][..length];
                let expected = montgomery::tests::rem_big(&integer_be(input), &fr_modulus());
                let mut output = Fr::ZERO;
                Fr::reduce_be_into(input, &mut scratch, &mut output).unwrap();
                assert_eq!(
                    output.encode(),
                    fr_bytes(&montgomery::tests::narrow(&expected)),
                    "{pattern} {length}"
                );
            }
        }
    }

    #[test]
    fn a_rejected_wide_reduction_into_fp_leaves_the_output_unchanged() {
        let mut scratch = FpReductionScratch::ZERO;
        let mut output = Fp::ONE;
        let result =
            Fp::reduce_be_into(&[0xFF; reduction::MAX_WIDE_BYTES + 1], &mut scratch, &mut output);
        assert_eq!(result, Err(ReduceError::TooLong));
        assert_eq!(output.limbs, Fp::ONE.limbs);
    }

    #[test]
    fn a_rejected_wide_reduction_into_fr_leaves_the_output_unchanged() {
        let mut scratch = FrReductionScratch::ZERO;
        let mut output = Fr::ONE;
        let result =
            Fr::reduce_be_into(&[0xFF; reduction::MAX_WIDE_BYTES + 1], &mut scratch, &mut output);
        assert_eq!(result, Err(ReduceError::TooLong));
        assert_eq!(output.limbs, Fr::ONE.limbs);
    }

    #[test]
    fn canonical_reduction_into_fp_matches_the_integer_remainder_at_the_encoded_width() {
        let mut scratch = FpReductionScratch::ZERO;
        let modulus = fp_bytes(montgomery::FP_MODULUS.limbs());
        for input in [[0xFF; FP_BYTES], [0x81; FP_BYTES], [0; FP_BYTES], modulus] {
            let expected = montgomery::tests::rem_big(&integer_be(&input), &fp_modulus());
            let reduced =
                reduction::reduce_canonical_bytes(&input, &montgomery::FP_MODULUS, &mut scratch);
            assert_eq!(montgomery::tests::big(reduced), expected, "{input:?}");
        }
    }

    #[test]
    fn canonical_reduction_into_fr_matches_the_integer_remainder_at_the_encoded_width() {
        let mut scratch = FrReductionScratch::ZERO;
        let mut modulus = fr_bytes(montgomery::FR_MODULUS.limbs());
        modulus.reverse();
        for input in [[0xFF; FR_BYTES], [0x81; FR_BYTES], [0; FR_BYTES], modulus] {
            let expected = montgomery::tests::rem_big(&integer_be(&input), &fr_modulus());
            let mut output = [0xA5; FR_BYTES];
            Fr::reduce_be_to_bytes(&input, &mut scratch, &mut output);
            assert_eq!(output, fr_bytes(&montgomery::tests::narrow(&expected)), "{input:?}");
        }
    }

    #[test]
    fn sum_products_accepts_eight_maximal_terms_without_overflow() {
        let max_element = Fp::ZERO.sub(&Fp::ONE);
        let terms = [&max_element; 8];
        let sum = Fp::sum_products(&terms, &terms);
        let mut expected = Fp::ZERO;
        for _ in 0_u32..8_u32 {
            expected = expected.add(&max_element.mul(&max_element));
        }
        assert!(sum.eql(&expected));
    }

    #[test]
    fn secret_scratch_debug_output_is_redacted() {
        assert_eq!(format!("{:?}", SecretScratch::ZERO), "SecretScratch(<redacted>)");
    }
}
