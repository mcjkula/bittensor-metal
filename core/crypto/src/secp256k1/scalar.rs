//! The field of scalars of secp256k1: the integers modulo the group order n, in four 64-bit
//! limbs.
//!
//! Every public operation holds the data-independent timing mode while it runs. A reduction
//! folds the high limbs through `2^256 - n`, which is below 2^129, and one conditional
//! subtraction of n leaves the canonical value.

use core::error::Error;
use core::{fmt, iter};

use bittensor_timing::{Choice, DataIndependentTiming, Select as _};
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

/// Bytes of an encoded scalar.
pub const ENCODED_BYTES: usize = 32;

/// Limbs of a scalar.
pub(crate) const LIMB_COUNT: usize = 4;

/// Limbs of the 512-bit integer that a reduction takes.
const WIDE_LIMB_COUNT: usize = 8;

/// Limbs of a 192-bit signed GLV lattice product (`|r1|, |r2| < 2^128 < 2^191`).
const GLV_LIMB_COUNT: usize = 3;

/// Bits of a limb.
const LIMB_BITS: u32 = 64;

/// Bytes of a limb.
const LIMB_BYTES: usize = 8;

/// The group order n, least significant limb first.
pub(crate) const MODULUS: [u64; LIMB_COUNT] =
    [0xBFD2_5E8C_D036_4141, 0xBAAE_DCE6_AF48_A03B, 0xFFFF_FFFF_FFFF_FFFE, 0xFFFF_FFFF_FFFF_FFFF];

/// `2^256 - n`, the factor that folds a high limb into the low ones; it fits three limbs.
const COMPLEMENT: [u64; 3] = [0x402D_A173_2FC9_BEBF, 0x4551_2319_50B7_5FC4, 0x1];

/// Low limb of `2^256 - n`.
const COMPLEMENT_0: u64 = COMPLEMENT[0];

/// Middle limb of `2^256 - n`.
const COMPLEMENT_1: u64 = COMPLEMENT[1];

const _: () = assert!(COMPLEMENT[2] == 1, "fold unrolls the top limb of 2^256 - n as an add");

/// `(n + 1) / 2`, the least scalar that low-S normalization negates.
const HALF_PLUS_ONE: [u64; LIMB_COUNT] =
    [0xDFE9_2F46_681B_20A1, 0x5D57_6E73_57A4_501D, 0xFFFF_FFFF_FFFF_FFFF, 0x7FFF_FFFF_FFFF_FFFF];

/// Babai rounding multiplier `round(2^384 * b2 / n)` for GLV scalar splitting.
const GLV_G1: [u64; LIMB_COUNT] =
    [0xE893_209A_45DB_B031, 0x3DAA_8A14_71E8_CA7F, 0xE86C_90E4_9284_EB15, 0x3086_D221_A7D4_6BCD];

/// Babai rounding multiplier `round(2^384 * (-b1) / n)` for GLV scalar splitting.
const GLV_G2: [u64; LIMB_COUNT] =
    [0x1571_B4AE_8AC4_7F71, 0x2212_08AC_9DF5_06C6, 0x6F54_7FA9_0ABF_E4C4, 0xE443_7ED6_010E_8828];

/// GLV lattice vector component `a1 = b2` in three 64-bit limbs.
const GLV_A1: [u64; GLV_LIMB_COUNT] = [0xE86C_90E4_9284_EB15, 0x3086_D221_A7D4_6BCD, 0];

/// GLV lattice vector component `-b1` in three 64-bit limbs.
const GLV_MINUS_B1: [u64; GLV_LIMB_COUNT] = [0x6F54_7FA9_0ABF_E4C3, 0xE443_7ED6_010E_8828, 0];

/// GLV lattice vector component `a2 = a1 - b1` in three 64-bit limbs.
const GLV_A2: [u64; GLV_LIMB_COUNT] = [0x57C1_108D_9D44_CFD8, 0x14CA_50F7_A8E2_F3F6, 1];

/// High-limb rows folded in the first reduction pass (all four high limbs of a 512-bit product).
const FIRST_FOLD_ROWS: usize = 4;

/// High-limb rows folded in the second reduction pass (`W1 < 2^385`, so limb 7 is zero).
const SECOND_FOLD_ROWS: usize = 3;

/// Fixed array of secret scalar limbs wiped through [`crate::wipe::u64s`].
struct LimbScratch<const N: usize>([u64; N]);

impl<const N: usize> LimbScratch<N> {
    /// All-zero scratch limbs.
    const ZERO: Self = Self([0; N]);
}

impl<const N: usize> Zeroize for LimbScratch<N> {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn zeroize(&mut self) {
        crate::wipe::u64s(&mut self.0);
    }
}

/// One 128-bit signed half-scalar from a secp256k1 GLV decomposition.
#[derive(Clone, Copy)]
pub(crate) struct GlvHalfScalar {
    /// Absolute value below 2^128.
    pub magnitude: u128,
    /// Whether the half-scalar is negated.
    pub negative: bool,
}

/// GLV endomorphism split `first + second * lambda == k (mod n)`.
#[derive(Clone, Copy)]
pub(crate) struct GlvSplit {
    /// Constant half-scalar.
    pub first: GlvHalfScalar,
    /// Endomorphism (`lambda`) half-scalar.
    pub second: GlvHalfScalar,
}

impl GlvSplit {
    /// Zero split used when multiplying the point at infinity.
    pub(crate) const ZERO: Self = Self {
        first: GlvHalfScalar { magnitude: 0, negative: false },
        second: GlvHalfScalar { magnitude: 0, negative: false },
    };
}

/// A scalar below n.
///
/// The limbs are wiped when the value is dropped. The type is neither `Clone` nor `PartialEq`,
/// and its `Debug` output holds no limb of it.
#[clippy::has_significant_drop]
pub struct Scalar {
    /// The value, least significant limb first, below n. Wiped on drop.
    limbs: [u64; LIMB_COUNT],
}

impl Scalar {
    /// Returns zero.
    #[must_use]
    pub const fn zero() -> Self {
        Self { limbs: [0; LIMB_COUNT] }
    }

    /// Returns one.
    #[must_use]
    pub const fn one() -> Self {
        Self { limbs: [1, 0, 0, 0] }
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns the scalar encoded big-endian by `bytes`.
    pub fn decode(bytes: &[u8; ENCODED_BYTES]) -> Result<Self, DecodeError> {
        let _timing_guard = DataIndependentTiming::enable();
        let mut scalar = Self::zero();
        decode_into_in_timing(bytes, &mut scalar)?;
        Ok(scalar)
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns the private key encoded big-endian by `bytes`.
    pub fn decode_private_key(bytes: &[u8; ENCODED_BYTES]) -> Result<Self, PrivateKeyError> {
        let mut scalar = Self::zero();
        Self::decode_private_key_into(bytes, &mut scalar)?;
        Ok(scalar)
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Writes the private key encoded big-endian by `bytes` into `output`, leaving `output`
    /// untouched on failure.
    pub fn decode_private_key_into(
        bytes: &[u8; ENCODED_BYTES],
        output: &mut Self,
    ) -> Result<(), PrivateKeyError> {
        let _timing_guard = DataIndependentTiming::enable();
        let (chunks, _) = bytes.as_chunks::<LIMB_BYTES>();
        let mut borrow = false;
        let mut nonzero: u64 = 0;
        // reason: the last chunk is the lowest limb. Each limb is read once here and once when
        // written below so that one word of the value is held at a time.
        for (chunk, modulus) in chunks.iter().rev().zip(&MODULUS) {
            let limb = u64::from_be_bytes(bittensor_timing::read_opaque(chunk));
            nonzero |= limb;
            (_, borrow) = limb.borrowing_sub(*modulus, borrow);
        }
        let is_below = u8::from(!bittensor_timing::is_zero_u64(u64::from(borrow)));
        let is_nonzero = u8::from(!bittensor_timing::is_zero_u64(nonzero));
        if !bittensor_timing::opaque_predicate(is_below & is_nonzero) {
            return Err(PrivateKeyError::InvalidPrivateKey);
        }
        // reason: the four big-endian chunks fill the four limbs, the last chunk the lowest.
        for (limb, chunk) in output.limbs.iter_mut().rev().zip(chunks) {
            *limb = u64::from_be_bytes(bittensor_timing::read_opaque(chunk));
        }
        Ok(())
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns the big-endian integer `bytes` modulo n via a single conditional subtraction
    /// (since `2^256 < 2n`).
    #[must_use]
    pub fn reduce(bytes: &[u8; ENCODED_BYTES]) -> Self {
        Self::reduce_with_carry(bytes).0
    }

    /// Returns `(bytes mod n, overflow)` where `overflow` is `1` when the 256-bit big-endian
    /// integer `bytes` is `n` or more and `0` otherwise.
    pub(crate) fn reduce_with_carry(bytes: &[u8; ENCODED_BYTES]) -> (Self, u8) {
        let _timing_guard = DataIndependentTiming::enable();
        let mut value = Zeroizing::new(LimbScratch::<LIMB_COUNT>::ZERO);
        let (chunks, _) = bytes.as_chunks::<LIMB_BYTES>();
        // reason: the four big-endian chunks fill the four limbs, the last chunk the lowest.
        for (limb, chunk) in value.0.iter_mut().rev().zip(chunks) {
            *limb = u64::from_be_bytes(*chunk);
        }
        let mut difference = Zeroizing::new(LimbScratch::<LIMB_COUNT>::ZERO);
        let borrow = subtract_words(&value.0, &MODULUS, &mut difference.0);
        let overflow = borrow ^ 1;
        let mut output = Self::zero();
        <[u64; LIMB_COUNT]>::select_into(
            &difference.0,
            &value.0,
            choice(overflow),
            &mut output.limbs,
        );
        let [overflow_byte, ..] = overflow.to_le_bytes();
        (output, overflow_byte)
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns the canonical big-endian encoding.
    #[must_use]
    pub fn encode(&self) -> [u8; ENCODED_BYTES] {
        let mut bytes = [0; ENCODED_BYTES];
        self.encode_into(&mut bytes);
        bytes
    }

    /// Writes the canonical big-endian encoding into `output`.
    pub(crate) fn encode_into(&self, output: &mut [u8; ENCODED_BYTES]) {
        let _timing_guard = DataIndependentTiming::enable();
        let (chunks, _) = output.as_chunks_mut::<LIMB_BYTES>();
        // reason: the four limbs fill the four big-endian chunks, the lowest limb the last.
        for (chunk, limb) in chunks.iter_mut().zip(self.limbs.iter().rev()) {
            *chunk = limb.to_be_bytes();
        }
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns `self + other` modulo n via one 4-limb add and one conditional subtraction
    /// (since `self, other < n` implies `self + other < 2n`).
    #[must_use]
    pub fn add(&self, other: &Self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        let mut sum = Zeroizing::new(LimbScratch::<LIMB_COUNT>::ZERO);
        let mut carry = false;
        // reason: all three arrays hold four limbs.
        for (slot, (left, right)) in sum.0.iter_mut().zip(self.limbs.iter().zip(other.limbs.iter()))
        {
            let (word, next_carry) = left.carrying_add(*right, carry);
            *slot = word;
            carry = next_carry;
        }
        let mut difference = Zeroizing::new(LimbScratch::<LIMB_COUNT>::ZERO);
        let borrow = subtract_words(&sum.0, &MODULUS, &mut difference.0);
        let reduce = u64::from(carry) | (borrow ^ 1);
        let mut output = Self::zero();
        <[u64; LIMB_COUNT]>::select_into(&difference.0, &sum.0, choice(reduce), &mut output.limbs);
        output
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns `self - other` modulo n.
    #[must_use]
    pub fn sub(&self, other: &Self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        let mut output = Self::zero();
        sub_limbs_into(&self.limbs, &other.limbs, &mut output.limbs);
        output
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns `n - self`, or zero for zero.
    #[must_use]
    pub fn negate(&self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        let mut output = Self::zero();
        sub_limbs_into(&[0; LIMB_COUNT], &self.limbs, &mut output.limbs);
        output
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns `self * other` modulo n.
    #[must_use]
    pub fn mul(&self, other: &Self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        let mut output = Self::zero();
        mul_limbs_into(&self.limbs, &other.limbs, &mut output.limbs);
        output
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns the inverse `self^(-1) mod n`, or zero for zero, via constant-time
    /// Bernstein-Yang `safegcd`.
    #[must_use]
    pub fn inverse(&self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        Self { limbs: crate::safegcd::invert(&self.limbs, &crate::safegcd::SECP256K1_N) }
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns `self` or `n - self`, whichever is below `(n + 1) / 2`.
    #[must_use]
    pub fn low_s(&self) -> Self {
        self.low_s_with_flag().0
    }

    /// Returns `(min(self, n - self), negated)` where `negated` is `1` when `self >= (n + 1) / 2`
    /// and `0` otherwise.
    pub(crate) fn low_s_with_flag(&self) -> (Self, u8) {
        let _timing_guard = DataIndependentTiming::enable();
        let mut output = Self::zero();
        let negated = self.half_representative_into(&mut output.limbs);
        (output, negated.get())
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns whether the scalar is zero.
    #[must_use]
    pub fn is_zero(&self) -> bool {
        let _timing_guard = DataIndependentTiming::enable();
        let [limb0, limb1, limb2, limb3] = self.limbs;
        bittensor_timing::is_zero_u64(limb0 | limb1 | limb2 | limb3)
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns whether `self` and `other` are the same scalar.
    #[must_use]
    pub fn equivalent(&self, other: &Self) -> bool {
        let _timing_guard = DataIndependentTiming::enable();
        let mut differing: u64 = 0;
        // reason: both scalars hold four limbs.
        for (left, right) in self.limbs.iter().zip(other.limbs.iter()) {
            differing |= left ^ right;
        }
        bittensor_timing::is_zero_u64(differing)
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns whether the scalar is below `(n + 1) / 2`.
    #[must_use]
    pub fn is_low_s(&self) -> bool {
        let _timing_guard = DataIndependentTiming::enable();
        let mut difference = Zeroizing::new(LimbScratch::<LIMB_COUNT>::ZERO);
        let borrow = subtract_words(&self.limbs, &HALF_PLUS_ONE, &mut difference.0);
        let [low, ..] = bittensor_timing::opaque_u64(borrow).to_le_bytes();
        bittensor_timing::opaque_predicate(low)
    }

    /// The limbs, least significant first.
    pub(crate) const fn limbs(&self) -> &[u64; LIMB_COUNT] {
        &self.limbs
    }

    /// Writes `min(self, n - self)` into `output` and returns whether `self` was negated, in
    /// constant time for a caller already holding data-independent timing mode.
    pub(crate) fn half_representative_into(&self, output: &mut [u64; LIMB_COUNT]) -> Choice {
        let mut difference = Zeroizing::new(LimbScratch::<LIMB_COUNT>::ZERO);
        let borrow = subtract_words(&self.limbs, &HALF_PLUS_ONE, &mut difference.0);
        let is_high = choice(borrow ^ 1);
        let mut negated = Zeroizing::new(LimbScratch::<LIMB_COUNT>::ZERO);
        sub_limbs_into(&[0; LIMB_COUNT], &self.limbs, &mut negated.0);
        <[u64; LIMB_COUNT]>::select_into(&negated.0, &self.limbs, is_high, output);
        is_high
    }

    /// Splits a public scalar `k` into two signed 128-bit half-scalars such that
    /// `first + second * lambda == k (mod n)`.
    ///
    /// Because Babai rounding guarantees `|r1|, |r2| < 2^128 < 2^191`, exact 3-limb (192-bit)
    /// wrapping products `r2 = c1 * (-b1) - c2 * b2` and `r1 = k - c1 * a1 - c2 * a2` recover
    /// both signed half-scalars without modular reductions.
    pub(crate) fn split_lambda_public(&self) -> GlvSplit {
        let c1 = mul_shift_384(&self.limbs, &GLV_G1);
        let c2 = mul_shift_384(&self.limbs, &GLV_G2);
        let r2 = sub_192(&mul_128x192(c1, &GLV_MINUS_B1), &mul_128x192(c2, &GLV_A1));
        let [k0, k1, k2, _] = self.limbs;
        let r1_mid = sub_192(&[k0, k1, k2], &mul_128x192(c1, &GLV_A1));
        let r1 = sub_192(&r1_mid, &mul_128x192(c2, &GLV_A2));
        GlvSplit { first: signed_from_192(&r1), second: signed_from_192(&r2) }
    }
}

impl Zeroize for Scalar {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn zeroize(&mut self) {
        crate::wipe::u64s(&mut self.limbs);
    }
}

impl Drop for Scalar {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl ZeroizeOnDrop for Scalar {}

impl fmt::Debug for Scalar {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Scalar(<redacted>)")
    }
}

/// Reasons bytes are no scalar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    /// The value is the group order or more.
    NonCanonical,
}

impl fmt::Display for DecodeError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::NonCanonical => f.write_str("scalar is not below the group order"),
        }
    }
}

impl Error for DecodeError {}

/// Reasons bytes are no private key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrivateKeyError {
    /// The value is zero, or the group order or more.
    InvalidPrivateKey,
}

impl fmt::Display for PrivateKeyError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::InvalidPrivateKey => {
                f.write_str("private key is zero or not below the group order")
            }
        }
    }
}

impl Error for PrivateKeyError {}

/// Writes the scalar encoded big-endian by `bytes` into `output`, for a caller that holds the
/// timing mode.
fn decode_into_in_timing(
    bytes: &[u8; ENCODED_BYTES],
    output: &mut Scalar,
) -> Result<(), DecodeError> {
    let (chunks, _) = bytes.as_chunks::<LIMB_BYTES>();
    let mut borrow = false;
    // reason: the last chunk is the lowest limb. Each limb is read where it is used, here and
    // below, so that one word of the value is held at a time: held whole, on Cortex-M33 three
    // words of a private key spilled to the frame, where no wipe reaches them.
    for (chunk, modulus) in chunks.iter().rev().zip(&MODULUS) {
        let limb = u64::from_be_bytes(bittensor_timing::read_opaque(chunk));
        (_, borrow) = limb.borrowing_sub(*modulus, borrow);
    }
    if bittensor_timing::is_zero_u64(u64::from(borrow)) {
        return Err(DecodeError::NonCanonical);
    }
    // reason: the four big-endian chunks fill the four limbs, the last chunk the lowest.
    for (limb, chunk) in output.limbs.iter_mut().rev().zip(chunks) {
        *limb = u64::from_be_bytes(bittensor_timing::read_opaque(chunk));
    }
    Ok(())
}

/// Writes `left - right` modulo n into `output`, for two values below n.
fn sub_limbs_into(
    left: &[u64; LIMB_COUNT],
    right: &[u64; LIMB_COUNT],
    output: &mut [u64; LIMB_COUNT],
) {
    let mut difference = Zeroizing::new(LimbScratch::<LIMB_COUNT>::ZERO);
    let borrow = subtract_words(left, right, &mut difference.0);
    let mask = bittensor_timing::opaque_u64(0_u64.wrapping_sub(borrow));
    let mut carry = false;
    // reason: all three arrays hold four limbs each.
    for (slot, (&word, &order_word)) in output.iter_mut().zip(difference.0.iter().zip(&MODULUS)) {
        let (sum, next_carry) = word.carrying_add(order_word & mask, carry);
        *slot = sum;
        carry = next_carry;
    }
}

/// Writes the 512-bit product `left * right` into `product` (which must be zero-initialized).
fn mul_wide_limbs(
    left: &[u64; LIMB_COUNT],
    right: &[u64; LIMB_COUNT],
    product: &mut [u64; WIDE_LIMB_COUNT],
) {
    for (row, &left_limb) in left.iter().enumerate() {
        let mut carry: u64 = 0;
        // reason: row `row` adds four products from limb `row` on and writes its carry to limb
        // `row + 4`, which no earlier row reached; the multiplier zero takes that carry.
        for (slot, &right_limb) in product.iter_mut().skip(row).zip(right.iter().chain(&[0])) {
            let (low, high) = left_limb.carrying_mul_add(right_limb, *slot, carry);
            *slot = low;
            carry = high;
        }
    }
}

/// Returns `round(left * right / 2^384)` as a 128-bit integer `[low, high]` (public GLV helper).
fn mul_shift_384(left: &[u64; LIMB_COUNT], right: &[u64; LIMB_COUNT]) -> [u64; 2] {
    let mut product = [0_u64; WIDE_LIMB_COUNT];
    mul_wide_limbs(left, right, &mut product);
    let round_bit = product[5] >> 63_u32;
    let (low, carry0) = product[6].carrying_add(round_bit, false);
    let (high, _) = product[7].carrying_add(0, carry0);
    [low, high]
}

/// Returns `factor * basis mod 2^192` for a 128-bit `factor` and 192-bit `basis` (public GLV).
fn mul_128x192(factor: [u64; 2], basis: &[u64; GLV_LIMB_COUNT]) -> [u64; GLV_LIMB_COUNT] {
    let [f0, f1] = factor;
    let [b0, b1, b2] = *basis;
    let (p0, carry0) = f0.carrying_mul_add(b0, 0, 0);
    let (p1, carry1) = f0.carrying_mul_add(b1, carry0, 0);
    let p2 = f0.wrapping_mul(b2).wrapping_add(carry1);
    let (q1, carry2) = f1.carrying_mul_add(b0, p1, 0);
    let q2 = f1.wrapping_mul(b1).wrapping_add(p2).wrapping_add(carry2);
    [p0, q1, q2]
}

/// Returns `left - right mod 2^192` (public GLV).
fn sub_192(left: &[u64; GLV_LIMB_COUNT], right: &[u64; GLV_LIMB_COUNT]) -> [u64; GLV_LIMB_COUNT] {
    let (d0, borrow0) = left[0].borrowing_sub(right[0], false);
    let (d1, borrow1) = left[1].borrowing_sub(right[1], borrow0);
    let (d2, _) = left[2].borrowing_sub(right[2], borrow1);
    [d0, d1, d2]
}

/// Converts a 192-bit two's-complement signed integer known to satisfy `|value| < 2^128` into a
/// [`GlvHalfScalar`].
fn signed_from_192(limbs: &[u64; GLV_LIMB_COUNT]) -> GlvHalfScalar {
    let [low, high, top] = *limbs;
    let bits = u128::from(low) | (u128::from(high) << LIMB_BITS);
    if (top >> 63_u32) != 0 {
        GlvHalfScalar { magnitude: 0_u128.wrapping_sub(bits), negative: true }
    } else {
        GlvHalfScalar { magnitude: bits, negative: false }
    }
}

/// Writes `left * right` modulo n into `output`, for two values below 2^256.
// reason: one copy for every caller: inlined, the Cortex-M33 KAT link took 9,008 more bytes of
// code and ECDSA signing 152 more bytes of stack.
#[inline(never)]
fn mul_limbs_into(
    left: &[u64; LIMB_COUNT],
    right: &[u64; LIMB_COUNT],
    output: &mut [u64; LIMB_COUNT],
) {
    let mut product = Zeroizing::new(LimbScratch::<WIDE_LIMB_COUNT>::ZERO);
    mul_wide_limbs(left, right, &mut product.0);
    reduce_wide_into(&mut product.0, output);
}

/// Writes the 512-bit `wide` modulo n into `output`; `wide` is consumed as scratch.
///
/// With `C = 2^256 - n < 1.271 * 2^128`:
/// - `fold::<4>` leaves `W1 < 1.271 * 2^384` (limb 7 is zero, 3 high limbs remain);
/// - `fold::<3>` leaves `W2 < 2.616 * 2^256` (limb 4 is at most 2, limbs 5..8 are zero);
/// - `fold::<1>` leaves `W3 < 2^256 + 2C < 2n` (limb 4 is 0 or 1);
/// - one carry-aware conditional subtraction of `n` yields the canonical residue.
fn reduce_wide_into(wide: &mut [u64; WIDE_LIMB_COUNT], output: &mut [u64; LIMB_COUNT]) {
    fold::<FIRST_FOLD_ROWS>(wide);
    fold::<SECOND_FOLD_ROWS>(wide);
    fold::<1>(wide);
    let [low @ .., carry, _, _, _] = &*wide;
    let mut difference = Zeroizing::new(LimbScratch::<LIMB_COUNT>::ZERO);
    let borrow = subtract_words(low, &MODULUS, &mut difference.0);
    let reduce = carry | (borrow ^ 1);
    <[u64; LIMB_COUNT]>::select_into(&difference.0, low, choice(reduce), output);
}

/// Replaces `value` by its low four limbs plus its `ROWS` high limbs times `2^256 - n`.
// reason: const generic row count lets each fold run only its rows and limbs: the Cortex-M33
// KAT runs 0.88 million fewer instructions than with a single runtime count.
fn fold<const ROWS: usize>(value: &mut [u64; WIDE_LIMB_COUNT]) {
    let mut product = Zeroizing::new(LimbScratch::<WIDE_LIMB_COUNT>::ZERO);
    for (row, &high) in value.iter().skip(LIMB_COUNT).take(ROWS).enumerate() {
        if let Some([slot0, slot1, slot2, slot3, ..]) = product.0.get_mut(row..) {
            let (lo0, carry0) = high.carrying_mul_add(COMPLEMENT_0, *slot0, 0);
            *slot0 = lo0;
            let (lo1, carry1) = high.carrying_mul_add(COMPLEMENT_1, *slot1, carry0);
            *slot1 = lo1;
            let (sum2_a, carry2_a) = slot2.carrying_add(high, false);
            let (sum2_b, carry2_b) = sum2_a.carrying_add(carry1, false);
            *slot2 = sum2_b;
            *slot3 = u64::from(carry2_a).wrapping_add(u64::from(carry2_b));
        }
    }
    let mut carry = false;
    let low_limbs = value.iter().take(LIMB_COUNT).chain(iter::repeat(&0));
    // reason: the products reach `ROWS + 4` limbs and their sum with the low limbs fits them,
    // so the limbs above stay zero and no carry leaves the last.
    for (slot, low) in product.0.iter_mut().take(ROWS.wrapping_add(LIMB_COUNT)).zip(low_limbs) {
        let (sum, next_carry) = slot.carrying_add(*low, carry);
        *slot = sum;
        carry = next_carry;
    }
    *value = product.0;
}

/// Writes `left - right` modulo 2^256 to `difference` and returns the borrow, 0 or 1.
fn subtract_words(
    left: &[u64; LIMB_COUNT],
    right: &[u64; LIMB_COUNT],
    difference: &mut [u64; LIMB_COUNT],
) -> u64 {
    let mut borrow = false;
    // reason: the three arrays hold four limbs each.
    for (slot, (&minuend, &subtrahend)) in difference.iter_mut().zip(left.iter().zip(right)) {
        (*slot, borrow) = minuend.borrowing_sub(subtrahend, borrow);
    }
    u64::from(borrow)
}

/// The choice of the low bit of `bit`.
const fn choice(bit: u64) -> Choice {
    let [low, ..] = bit.to_le_bytes();
    Choice::from_low_bit(low)
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::format;
    use core::str;

    use testing::SplitMix64;

    use super::*;

    /// GLV endomorphism eigenvalue `lambda` (`lambda^3 == 1 mod n`) used to verify GLV splits.
    const TEST_GLV_LAMBDA: [u64; LIMB_COUNT] = [
        0xDF02_967C_1B23_BD72,
        0x122E_22EA_2081_6678,
        0xA526_1C02_8812_645A,
        0x5363_AD4C_C05C_30E0,
    ];

    /// Scalar decoding boundary test rows.
    const DECODING_ROWS: [DecodingRow; 7] = [
        DecodingRow {
            text: "0000000000000000000000000000000000000000000000000000000000000000",
            limbs: [0, 0, 0, 0],
            canonical: true,
        },
        DecodingRow {
            text: "0000000000000000000000000000000000000000000000000000000000000001",
            limbs: [1, 0, 0, 0],
            canonical: true,
        },
        DecodingRow {
            text: "21282f363d444b525960676e757c838a91989fa6adb4bbc2c9d0d7dee5ecf3fa",
            limbs: [
                0xC9D0_D7DE_E5EC_F3FA,
                0x9198_9FA6_ADB4_BBC2,
                0x5960_676E_757C_838A,
                0x2128_2F36_3D44_4B52,
            ],
            canonical: true,
        },
        DecodingRow {
            text: "fffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd0364140",
            limbs: [
                0xBFD2_5E8C_D036_4140,
                0xBAAE_DCE6_AF48_A03B,
                0xFFFF_FFFF_FFFF_FFFE,
                0xFFFF_FFFF_FFFF_FFFF,
            ],
            canonical: true,
        },
        DecodingRow {
            text: "fffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd0364141",
            limbs: [0, 0, 0, 0],
            canonical: false,
        },
        DecodingRow {
            text: "fffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd0364142",
            limbs: [1, 0, 0, 0],
            canonical: false,
        },
        DecodingRow {
            text: "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
            limbs: [0x402D_A173_2FC9_BEBE, 0x4551_2319_50B7_5FC4, 1, 0],
            canonical: false,
        },
    ];

    /// An encoding, the limbs it reduces to, and whether it is canonical.
    struct DecodingRow {
        /// The big-endian hex encoding.
        text: &'static str,
        /// The limbs of the value modulo n.
        limbs: [u64; LIMB_COUNT],
        /// Whether the value is below n.
        canonical: bool,
    }

    /// The 32 bytes of the hex text `text`.
    fn hex(text: &str) -> [u8; ENCODED_BYTES] {
        let mut bytes = [0_u8; ENCODED_BYTES];
        let (pairs, _) = text.as_bytes().as_chunks::<2>();
        assert_eq!(pairs.len(), ENCODED_BYTES);
        // reason: the length of the text is asserted to be two digits per byte.
        for (slot, pair) in bytes.iter_mut().zip(pairs) {
            *slot = u8::from_str_radix(str::from_utf8(pair).unwrap(), 16).unwrap();
        }
        bytes
    }

    fn of(limbs: &[u64; LIMB_COUNT]) -> Scalar {
        Scalar { limbs: *limbs }
    }

    fn n_minus_one() -> Scalar {
        let [low, rest @ ..] = MODULUS;
        let [second, third, fourth] = rest;
        of(&[low.strict_sub(1), second, third, fourth])
    }

    #[test]
    fn the_constants_are_the_order_and_its_derived_values() {
        let mut sum = [0_u64; LIMB_COUNT];
        let mut carry = false;
        let complement = COMPLEMENT.iter().chain(&[0]);
        // reason: n holds four limbs, and its complement three and a zero.
        let addends = MODULUS.iter().zip(complement);
        // reason: the sum and the addends hold four limbs each.
        for (slot, (&order, &folded)) in sum.iter_mut().zip(addends) {
            (*slot, carry) = order.carrying_add(folded, carry);
        }
        assert_eq!((sum, carry), ([0; LIMB_COUNT], true));
        assert_eq!(of(&HALF_PLUS_ONE).add(&of(&HALF_PLUS_ONE)).limbs(), &[1, 0, 0, 0]);
    }

    #[test]
    fn scalar_boundaries() {
        let n_minus_one = n_minus_one();
        let two = of(&[2, 0, 0, 0]);
        let [first, second, third, fourth] = MODULUS;
        let mut wide = [first, second, third, fourth, 0, 0, 0, 0];
        let mut reduced = [0_u64; LIMB_COUNT];
        reduce_wide_into(&mut wide, &mut reduced);
        assert_eq!(reduced, [0; LIMB_COUNT]);
        // Maximum 512-bit input `(2^256 - 1)^2` and `2^512 - 1`.
        let max_u256 = [u64::MAX; LIMB_COUNT];
        let mut max_wide = [u64::MAX; WIDE_LIMB_COUNT];
        reduce_wide_into(&mut max_wide, &mut reduced);
        let max_mod = Scalar::reduce(&[0xFF; ENCODED_BYTES]);
        // `2^512 - 1 = (2^256 - 1) * (2^256 + 1)`.
        let two_256_plus_one = max_mod.add(&two);
        assert_eq!(reduced, *max_mod.mul(&two_256_plus_one).limbs());
        let mut prod_max = [0_u64; WIDE_LIMB_COUNT];
        mul_wide_limbs(&max_u256, &max_u256, &mut prod_max);
        reduce_wide_into(&mut prod_max, &mut reduced);
        assert_eq!(reduced, *max_mod.mul(&max_mod).limbs());

        assert_eq!(n_minus_one.add(&Scalar::one()).limbs(), &[0; LIMB_COUNT]);
        assert_eq!(Scalar::zero().sub(&Scalar::one()).limbs(), n_minus_one.limbs());
        assert_eq!(two.mul(&two).limbs(), &[4, 0, 0, 0]);
        assert_eq!(n_minus_one.mul(&n_minus_one).limbs(), &[1, 0, 0, 0]);
        assert_eq!(Scalar::zero().inverse().limbs(), &[0; LIMB_COUNT]);
        assert_eq!(two.mul(&two.inverse()).limbs(), &[1, 0, 0, 0]);
        assert_eq!(Scalar::one().negate().limbs(), n_minus_one.limbs());
        assert_eq!(n_minus_one.low_s().limbs(), &[1, 0, 0, 0]);
        assert_eq!(Scalar::one().low_s().limbs(), &[1, 0, 0, 0]);
        let (low_n_minus_1, flag_high) = n_minus_one.low_s_with_flag();
        assert_eq!((low_n_minus_1.limbs(), flag_high), (&[1, 0, 0, 0], 1));
        let (low_one, flag_low) = Scalar::one().low_s_with_flag();
        assert_eq!((low_one.limbs(), flag_low), (&[1, 0, 0, 0], 0));
        let order = hex("fffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd0364141");
        assert_eq!(Scalar::decode(&order).err(), Some(DecodeError::NonCanonical));
        assert_eq!(Scalar::decode(&[0xFF; 32]).err(), Some(DecodeError::NonCanonical));
        let maximum = hex("fffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd0364140");
        assert_eq!(Scalar::decode(&maximum).unwrap().encode(), maximum);
    }

    #[test]
    fn private_key_decoding_rejects_zero_and_non_canonical_values() {
        let mut one = [0_u8; 32];
        let [.., last] = &mut one;
        *last = 1;
        assert_eq!(Scalar::decode_private_key(&one).unwrap().limbs(), &[1, 0, 0, 0]);
        for bytes in [[0xFF; 32], [0; 32]] {
            assert_eq!(
                Scalar::decode_private_key(&bytes).err(),
                Some(PrivateKeyError::InvalidPrivateKey)
            );
        }
        assert_eq!(Scalar::decode(&[0; 32]).unwrap().limbs(), &[0; LIMB_COUNT]);
    }

    #[test]
    fn decode_private_key_into_writes_in_place_and_preserves_output_on_failure() {
        let mut scalar = Scalar::zero();
        let mut one = [0; ENCODED_BYTES];
        let [.., last] = &mut one;
        *last = 1;
        assert_eq!(Scalar::decode_private_key_into(&one, &mut scalar), Ok(()));
        assert_eq!(scalar.limbs(), &[1, 0, 0, 0]);
        for invalid in [[0; ENCODED_BYTES], [0xFF; ENCODED_BYTES]] {
            assert_eq!(
                Scalar::decode_private_key_into(&invalid, &mut scalar),
                Err(PrivateKeyError::InvalidPrivateKey)
            );
            assert_eq!(scalar.limbs(), &[1, 0, 0, 0]);
        }
    }

    #[test]
    fn operations_on_one_scalar_as_both_operands() {
        let one = Scalar::one();
        let negated = one.negate();
        assert_eq!(Scalar::zero().sub(&one).limbs(), negated.limbs());
        assert_eq!(negated.negate().limbs(), &[1, 0, 0, 0]);
        assert_eq!(negated.low_s().limbs(), &[1, 0, 0, 0]);
        let two = one.add(&one);
        assert_eq!(two.mul(&two).limbs(), &[4, 0, 0, 0]);
        assert!(two.equivalent(&of(&[2, 0, 0, 0])));
        assert!(!two.equivalent(&one));
        assert!(one.is_low_s());
        assert!(!negated.is_low_s());
        assert!(Scalar::zero().is_zero());
        assert!(!one.is_zero());
    }

    #[test]
    fn decoding_and_reduction_read_big_endian_limbs() {
        for row in &DECODING_ROWS {
            let bytes = hex(row.text);
            let (reduced, overflow) = Scalar::reduce_with_carry(&bytes);
            assert_eq!(reduced.limbs(), &row.limbs, "{}", row.text);
            assert_eq!(overflow, u8::from(!row.canonical), "{}", row.text);
            assert_eq!(Scalar::reduce(&bytes).limbs(), &row.limbs, "{}", row.text);
            let decoded = Scalar::decode(&bytes);
            if row.canonical {
                let scalar = decoded.unwrap();
                assert_eq!(scalar.limbs(), &row.limbs);
                assert_eq!(scalar.encode(), bytes);
            } else {
                assert_eq!(decoded.err(), Some(DecodeError::NonCanonical), "{}", row.text);
            }
            let private_key = Scalar::decode_private_key(&bytes);
            let accepted = row.canonical && row.limbs != [0; LIMB_COUNT];
            assert_eq!(private_key.is_ok(), accepted, "{}", row.text);
        }
    }

    /// Converts a signed 128-bit GLV half-scalar back into a canonical scalar modulo `n`.
    fn half_to_scalar(half: &GlvHalfScalar) -> Scalar {
        let [b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15] =
            half.magnitude.to_le_bytes();
        let lo = u64::from_le_bytes([b0, b1, b2, b3, b4, b5, b6, b7]);
        let hi = u64::from_le_bytes([b8, b9, b10, b11, b12, b13, b14, b15]);
        let base = of(&[lo, hi, 0, 0]);
        if half.negative { base.negate() } else { base }
    }

    /// Verifies `first + second * lambda == scalar (mod n)`.
    fn assert_glv_split(scalar: &Scalar, lambda: &Scalar) {
        let split = scalar.split_lambda_public();
        let r1 = half_to_scalar(&split.first);
        let r2 = half_to_scalar(&split.second);
        let reconstructed = r1.add(&r2.mul(lambda));
        assert_eq!(reconstructed.limbs(), scalar.limbs());
    }

    #[test]
    fn glv_split_reconstructs_scalar_on_boundaries_and_random_draws() {
        let lambda = of(&TEST_GLV_LAMBDA);
        let half_plus = of(&HALF_PLUS_ONE);
        let half_minus = half_plus.sub(&Scalar::one());
        let boundaries = [
            Scalar::zero(),
            Scalar::one(),
            of(&[2, 0, 0, 0]),
            n_minus_one(),
            n_minus_one().sub(&Scalar::one()),
            half_minus,
            half_plus,
            of(&[0, 1 << 63_u32, 0, 0]),
            of(&[u64::MAX, u64::MAX, 0, 0]),
            of(&[0, 0, 1, 0]),
            of(&[0, 0, 0, 1 << 63_u32]),
            of(&[u64::MAX, u64::MAX, u64::MAX, (1 << 63_u32) - 1]),
            of(&[GLV_A1[0], GLV_A1[1], 0, 0]),
            of(&[GLV_MINUS_B1[0], GLV_MINUS_B1[1], 0, 0]),
            of(&[GLV_A2[0], GLV_A2[1], GLV_A2[2], 0]),
        ];

        for scalar in &boundaries {
            assert_glv_split(scalar, &lambda);
        }
        let mut rng = SplitMix64::new(0x5EC2_6C76_5017_0001);
        for _ in 0..1_000_u32 {
            let mut bytes = [0_u8; ENCODED_BYTES];
            for chunk in bytes.as_chunks_mut::<8>().0 {
                *chunk = rng.draw().to_le_bytes();
            }
            assert_glv_split(&Scalar::reduce(&bytes), &lambda);
        }
    }

    #[test]
    fn the_debug_output_of_a_scalar_holds_no_limb() {
        assert_eq!(format!("{:?}", Scalar::one()), "Scalar(<redacted>)");
    }

    #[test]
    fn errors_name_their_reason() {
        assert_eq!(format!("{}", DecodeError::NonCanonical), "scalar is not below the group order");
        assert_eq!(
            format!("{}", PrivateKeyError::InvalidPrivateKey),
            "private key is zero or not below the group order"
        );
    }
}
