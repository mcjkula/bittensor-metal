//! The field of scalars of secp256k1: the integers modulo the group order n, in four 64-bit
//! limbs.
//!
//! Every public operation holds the data-independent timing mode while it runs. A reduction
//! folds the high limbs through `2^256 - n`, which is below 2^129, and one conditional
//! subtraction of n leaves the canonical value.

use core::{fmt, iter};

use timing::{Choice, DataIndependentTiming};
use zeroize::Zeroizing;

use crate::cast;

/// Bytes of an encoded scalar.
pub const ENCODED_BYTES: usize = 32;

/// Limbs of a scalar.
pub(crate) const LIMB_COUNT: usize = 4;

/// Limbs of the 512-bit integer that a reduction takes.
const WIDE_LIMB_COUNT: usize = 8;

/// Bits of a limb.
const LIMB_BITS: u32 = 64;

/// Bytes of a limb.
const LIMB_BYTES: usize = 8;

/// The group order n, least significant limb first.
pub(crate) const MODULUS: [u64; LIMB_COUNT] =
    [0xBFD2_5E8C_D036_4141, 0xBAAE_DCE6_AF48_A03B, 0xFFFF_FFFF_FFFF_FFFE, 0xFFFF_FFFF_FFFF_FFFF];

/// `2^256 - n`, the factor that folds a high limb into the low ones; it fits three limbs.
const COMPLEMENT: [u64; 3] = [0x402D_A173_2FC9_BEBF, 0x4551_2319_50B7_5FC4, 0x1];

/// `(n + 1) / 2`, the least scalar that low-S normalization negates.
const HALF_PLUS_ONE: [u64; LIMB_COUNT] =
    [0xDFE9_2F46_681B_20A1, 0x5D57_6E73_57A4_501D, 0xFFFF_FFFF_FFFF_FFFF, 0x7FFF_FFFF_FFFF_FFFF];

/// GLV endomorphism scalar `lambda` (`lambda^3 = 1 mod n`, `lambda * G = (beta * G.x, G.y)`).
pub(crate) const GLV_LAMBDA: [u64; LIMB_COUNT] =
    [0xDF02_967C_1B23_BD72, 0x122E_22EA_2081_6678, 0xA526_1C02_8812_645A, 0x5363_AD4C_C05C_30E0];

/// Babai rounding multiplier `round(2^384 * b2 / n)` for GLV scalar splitting.
const GLV_G1: [u64; LIMB_COUNT] =
    [0xE893_209A_45DB_B031, 0x3DAA_8A14_71E8_CA7F, 0xE86C_90E4_9284_EB15, 0x3086_D221_A7D4_6BCD];

/// Babai rounding multiplier `round(2^384 * (-b1) / n)` for GLV scalar splitting.
const GLV_G2: [u64; LIMB_COUNT] =
    [0x1571_B4AE_8AC4_7F71, 0x2212_08AC_9DF5_06C6, 0x6F54_7FA9_0ABF_E4C4, 0xE443_7ED6_010E_8828];

/// GLV lattice vector component `-b1`.
const GLV_MINUS_B1: [u64; LIMB_COUNT] =
    [0x6F54_7FA9_0ABF_E4C3, 0xE443_7ED6_010E_8828, 0x0000_0000_0000_0000, 0x0000_0000_0000_0000];

/// GLV lattice vector component `-b2 mod n`.
const GLV_MINUS_B2: [u64; LIMB_COUNT] =
    [0xD765_CDA8_3DB1_562C, 0x8A28_0AC5_0774_346D, 0xFFFF_FFFF_FFFF_FFFE, 0xFFFF_FFFF_FFFF_FFFF];

/// The rows of the first two folds of a reduction, every high limb; the last two fold one.
const FULL_FOLD_ROWS: usize = 4;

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
pub struct Scalar {
    /// The value, least significant limb first, below n. The container wipes it on drop.
    limbs: Zeroizing<[u64; LIMB_COUNT]>,
}

impl Scalar {
    /// Returns zero.
    pub fn zero() -> Self {
        Self::from_limbs(&[0; LIMB_COUNT])
    }

    /// Returns one.
    pub fn one() -> Self {
        Self::from_limbs(&[1, 0, 0, 0])
    }

    /// Returns the scalar encoded big-endian by `bytes`.
    pub fn decode(bytes: &[u8; ENCODED_BYTES]) -> Result<Self, DecodeError> {
        let _timing_guard = DataIndependentTiming::enable();
        let mut scalar = Self::zero();
        decode_into_in_timing(bytes, &mut scalar)?;
        Ok(scalar)
    }

    /// Returns the private key encoded big-endian by `bytes`.
    pub fn decode_private_key(bytes: &[u8; ENCODED_BYTES]) -> Result<Self, PrivateKeyError> {
        let mut scalar = Self::zero();
        Self::decode_private_key_into(bytes, &mut scalar)?;
        Ok(scalar)
    }

    /// Writes the private key encoded big-endian by `bytes` into `output`, leaving `output`
    /// untouched on failure.
    pub fn decode_private_key_into(
        bytes: &[u8; ENCODED_BYTES],
        output: &mut Self,
    ) -> Result<(), PrivateKeyError> {
        let _timing_guard = DataIndependentTiming::enable();
        let (chunks, _) = bytes.as_chunks::<LIMB_BYTES>();
        let mut borrow: u64 = 0;
        let mut nonzero: u64 = 0;
        // reason: the last chunk is the lowest limb. Each limb is read once here and once when
        // written below so that one word of the value is held at a time.
        for (chunk, modulus) in chunks.iter().rev().zip(&MODULUS) {
            let limb = u64::from_be_bytes(timing::read_opaque(chunk));
            nonzero |= limb;
            (_, borrow) = subtract_word(limb, *modulus, borrow);
        }
        let is_below = u8::from(!timing::is_zero_u64(borrow));
        let is_nonzero = u8::from(!timing::is_zero_u64(nonzero));
        if !timing::opaque_predicate(is_below & is_nonzero) {
            return Err(PrivateKeyError::InvalidPrivateKey);
        }
        // reason: the four big-endian chunks fill the four limbs, the last chunk the lowest.
        for (limb, chunk) in output.limbs.iter_mut().rev().zip(chunks) {
            *limb = u64::from_be_bytes(timing::read_opaque(chunk));
        }
        Ok(())
    }

    /// Returns the big-endian integer `bytes` modulo n via a single conditional subtraction
    /// (since `2^256 < 2n`).
    pub fn reduce(bytes: &[u8; ENCODED_BYTES]) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        let mut value = [0_u64; LIMB_COUNT];
        let (chunks, _) = bytes.as_chunks::<LIMB_BYTES>();
        // reason: the four big-endian chunks fill the four limbs, the last chunk the lowest.
        for (limb, chunk) in value.iter_mut().rev().zip(chunks) {
            *limb = u64::from_be_bytes(*chunk);
        }
        let mut difference = [0_u64; LIMB_COUNT];
        let borrow = subtract_words(&value, &MODULUS, &mut difference);
        Self::from_limbs(&timing::select(difference, value, choice(borrow ^ 1)))
    }

    /// Returns the canonical big-endian encoding.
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

    /// Returns `self + other` modulo n via one 4-limb add and one conditional subtraction
    /// (since `self, other < n` implies `self + other < 2n`).
    pub fn add(&self, other: &Self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        let mut sum = [0_u64; LIMB_COUNT];
        let mut carry = false;
        // reason: all three arrays hold four limbs.
        for (slot, (left, right)) in sum.iter_mut().zip(self.limbs.iter().zip(other.limbs.iter())) {
            let (word, next_carry) = left.carrying_add(*right, carry);
            *slot = word;
            carry = next_carry;
        }
        let mut difference = [0_u64; LIMB_COUNT];
        let borrow = subtract_words(&sum, &MODULUS, &mut difference);
        let reduce = u64::from(carry) | (borrow ^ 1);
        Self::from_limbs(&timing::select(difference, sum, choice(reduce)))
    }

    /// Returns `self - other` modulo n.
    pub fn sub(&self, other: &Self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        Self::from_limbs(&sub_limbs(&self.limbs, &other.limbs))
    }

    /// Returns `n - self`, or zero for zero.
    pub fn negate(&self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        Self::from_limbs(&sub_limbs(&[0; LIMB_COUNT], &self.limbs))
    }

    /// Returns `self * other` modulo n.
    pub fn mul(&self, other: &Self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        Self::from_limbs(&mul_limbs(&self.limbs, &other.limbs))
    }

    /// Returns the inverse `self^(-1) mod n`, or zero for zero, via constant-time
    /// Bernstein-Yang `safegcd`.
    pub fn inverse(&self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        let inverted = crate::safegcd::invert(&self.limbs, &crate::safegcd::SECP256K1_N);
        Self::from_limbs(&inverted)
    }

    /// Returns `self` or `n - self`, whichever is below `(n + 1) / 2`.
    pub fn low_s(&self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        let mut difference = Zeroizing::new([0_u64; LIMB_COUNT]);
        let borrow = subtract_words(&self.limbs, &HALF_PLUS_ONE, &mut difference);
        let negated = Zeroizing::new(sub_limbs(&[0; LIMB_COUNT], &self.limbs));
        Self::from_limbs(&timing::select(*negated, *self.limbs, choice(borrow ^ 1)))
    }

    /// Returns whether the scalar is zero.
    pub fn is_zero(&self) -> bool {
        let _timing_guard = DataIndependentTiming::enable();
        let [limb0, limb1, limb2, limb3] = *self.limbs;
        timing::is_zero_u64(limb0 | limb1 | limb2 | limb3)
    }

    /// Returns whether `self` and `other` are the same scalar.
    pub fn equivalent(&self, other: &Self) -> bool {
        let _timing_guard = DataIndependentTiming::enable();
        let mut differing: u64 = 0;
        // reason: both scalars hold four limbs.
        for (left, right) in self.limbs.iter().zip(other.limbs.iter()) {
            differing |= left ^ right;
        }
        timing::is_zero_u64(differing)
    }

    /// Returns whether the scalar is below `(n + 1) / 2`.
    pub fn is_low_s(&self) -> bool {
        let _timing_guard = DataIndependentTiming::enable();
        let mut difference = Zeroizing::new([0_u64; LIMB_COUNT]);
        let borrow = subtract_words(&self.limbs, &HALF_PLUS_ONE, &mut difference);
        let [low, ..] = timing::opaque_u64(borrow).to_le_bytes();
        timing::opaque_predicate(low)
    }

    /// The limbs, least significant first.
    pub(crate) fn limbs(&self) -> &[u64; LIMB_COUNT] {
        &self.limbs
    }

    /// Returns `(min(self, n - self), is_negated)` in constant time for a caller already holding
    /// data-independent timing mode.
    pub(crate) fn half_representative(&self) -> ([u64; LIMB_COUNT], Choice) {
        let mut difference = Zeroizing::new([0_u64; LIMB_COUNT]);
        let borrow = subtract_words(&self.limbs, &HALF_PLUS_ONE, &mut difference);
        let is_high = choice(borrow ^ 1);
        let negated = Zeroizing::new(sub_limbs(&[0; LIMB_COUNT], &self.limbs));
        (timing::select(*negated, *self.limbs, is_high), is_high)
    }

    /// Splits a public scalar `k` into two signed 128-bit half-scalars such that
    /// `first + second * lambda == k (mod n)`.
    pub(crate) fn split_lambda_public(&self) -> GlvSplit {
        let c1 = mul_shift_384(&self.limbs, &GLV_G1);
        let c2 = mul_shift_384(&self.limbs, &GLV_G2);
        let term1 = mul_limbs(&c1, &GLV_MINUS_B1);
        let term2 = mul_limbs(&c2, &GLV_MINUS_B2);
        let r2 = add_limbs_public(&term1, &term2);
        let r2_lambda = mul_limbs(&r2, &GLV_LAMBDA);
        let r1 = sub_limbs(&self.limbs, &r2_lambda);
        GlvSplit { first: signed_128_public(&r1), second: signed_128_public(&r2) }
    }

    /// The scalar of `limbs`, which hold a value below n.
    fn from_limbs(limbs: &[u64; LIMB_COUNT]) -> Self {
        Self { limbs: Zeroizing::new(*limbs) }
    }
}

impl fmt::Debug for Scalar {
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
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::NonCanonical => f.write_str("scalar is not below the group order"),
        }
    }
}

impl core::error::Error for DecodeError {}

/// Reasons bytes are no private key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrivateKeyError {
    /// The value is zero, or the group order or more.
    InvalidPrivateKey,
}

impl fmt::Display for PrivateKeyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::InvalidPrivateKey => {
                f.write_str("private key is zero or not below the group order")
            }
        }
    }
}

impl core::error::Error for PrivateKeyError {}

/// Writes the scalar encoded big-endian by `bytes` into `output`, for a caller that holds the
/// timing mode.
fn decode_into_in_timing(
    bytes: &[u8; ENCODED_BYTES],
    output: &mut Scalar,
) -> Result<(), DecodeError> {
    let (chunks, _) = bytes.as_chunks::<LIMB_BYTES>();
    let mut borrow: u64 = 0;
    // reason: the last chunk is the lowest limb. Each limb is read where it is used, here and
    // below, so that one word of the value is held at a time: held whole, on Cortex-M33 three
    // words of a private key spilled to the frame, where no wipe reaches them.
    for (chunk, modulus) in chunks.iter().rev().zip(&MODULUS) {
        let limb = u64::from_be_bytes(timing::read_opaque(chunk));
        (_, borrow) = subtract_word(limb, *modulus, borrow);
    }
    if timing::is_zero_u64(borrow) {
        return Err(DecodeError::NonCanonical);
    }
    // reason: the four big-endian chunks fill the four limbs, the last chunk the lowest.
    for (limb, chunk) in output.limbs.iter_mut().rev().zip(chunks) {
        *limb = u64::from_be_bytes(timing::read_opaque(chunk));
    }
    Ok(())
}

/// Returns 1 when the big-endian integer `bytes` is n or more, else 0, without a branch.
pub(crate) fn is_at_least_order(bytes: &[u8; ENCODED_BYTES]) -> u8 {
    let mut limbs = Zeroizing::new([0_u64; LIMB_COUNT]);
    let (chunks, _) = bytes.as_chunks::<LIMB_BYTES>();
    // reason: the four big-endian chunks fill the four limbs, the last chunk the lowest.
    for (limb, chunk) in limbs.iter_mut().rev().zip(chunks) {
        *limb = u64::from_be_bytes(*chunk);
    }
    let mut difference = Zeroizing::new([0_u64; LIMB_COUNT]);
    let [low, ..] = (subtract_words(&limbs, &MODULUS, &mut difference) ^ 1).to_le_bytes();
    low
}

/// Returns `left - right` modulo n, for two values below n.
fn sub_limbs(left: &[u64; LIMB_COUNT], right: &[u64; LIMB_COUNT]) -> [u64; LIMB_COUNT] {
    let mut difference = Zeroizing::new([0_u64; LIMB_COUNT]);
    let borrow = subtract_words(left, right, &mut difference);
    let addend = Zeroizing::new(timing::select(MODULUS, [0; LIMB_COUNT], choice(borrow)));
    let mut output = [0_u64; LIMB_COUNT];
    let mut carry: u128 = 0;
    // reason: the three arrays hold four limbs each. Two limbs and a carry of 0 or 1 fit 65
    // bits.
    for (slot, (word, add)) in output.iter_mut().zip(difference.iter().zip(addend.iter())) {
        let sum = u128::from(*word).wrapping_add(u128::from(*add)).wrapping_add(carry);
        *slot = cast::truncate_u128_to_u64(sum);
        carry = sum >> LIMB_BITS;
    }
    output
}

/// Writes the 512-bit product `left * right` into `product` (which must be zero-initialized).
fn mul_wide_limbs(
    left: &[u64; LIMB_COUNT],
    right: &[u64; LIMB_COUNT],
    product: &mut [u64; WIDE_LIMB_COUNT],
) {
    for (row, left_limb) in left.iter().enumerate() {
        let mut carry: u128 = 0;
        // reason: row `row` adds four products from limb `row` on and writes its carry to limb
        // `row + 4`, which no earlier row reached; the multiplier zero takes that carry. With
        // M = 2^64 - 1, M * M + M + M = 2^128 - 1, so the carry fits a limb.
        for (slot, right_limb) in product.iter_mut().skip(row).zip(right.iter().chain(&[0])) {
            let total = u128::from(*left_limb)
                .wrapping_mul(u128::from(*right_limb))
                .wrapping_add(u128::from(*slot))
                .wrapping_add(carry);
            *slot = cast::truncate_u128_to_u64(total);
            carry = total >> LIMB_BITS;
        }
    }
}

/// Returns `round(left * right / 2^384)` as a 4-limb integer (public GLV helper).
fn mul_shift_384(left: &[u64; LIMB_COUNT], right: &[u64; LIMB_COUNT]) -> [u64; LIMB_COUNT] {
    let mut product = [0_u64; WIDE_LIMB_COUNT];
    mul_wide_limbs(left, right, &mut product);
    let round_bit = product[5] >> 63_u32;
    let (low, carry0) = product[6].carrying_add(round_bit, false);
    let (high, carry1) = product[7].carrying_add(0, carry0);
    [low, high, u64::from(carry1), 0]
}

/// Returns `left + right` modulo `n` for public scalars below `n`.
fn add_limbs_public(left: &[u64; LIMB_COUNT], right: &[u64; LIMB_COUNT]) -> [u64; LIMB_COUNT] {
    let mut sum = [0_u64; LIMB_COUNT];
    let mut carry = false;
    // reason: all three arrays hold four limbs.
    for (slot, (left_word, right_word)) in sum.iter_mut().zip(left.iter().zip(right)) {
        (*slot, carry) = left_word.carrying_add(*right_word, carry);
    }
    let mut difference = [0_u64; LIMB_COUNT];
    let borrow = subtract_words(&sum, &MODULUS, &mut difference);
    if carry || borrow == 0 { difference } else { sum }
}

/// Converts a reduced public scalar `limbs` (known to satisfy `min(r, n - r) < 2^128`) into a
/// signed 128-bit half-scalar.
fn signed_128_public(limbs: &[u64; LIMB_COUNT]) -> GlvHalfScalar {
    let mut difference = [0_u64; LIMB_COUNT];
    let borrow = subtract_words(limbs, &HALF_PLUS_ONE, &mut difference);
    if borrow == 0 {
        let negated = sub_limbs(&[0; LIMB_COUNT], limbs);
        GlvHalfScalar {
            magnitude: u128::from(negated[0]) | (u128::from(negated[1]) << LIMB_BITS),
            negative: true,
        }
    } else {
        GlvHalfScalar {
            magnitude: u128::from(limbs[0]) | (u128::from(limbs[1]) << LIMB_BITS),
            negative: false,
        }
    }
}

/// Returns `left * right` modulo n, for two values below 2^256.
// reason: one copy for every caller: inlined, the Cortex-M33 KAT link took 9,008 more bytes of
// code and ECDSA signing 152 more bytes of stack.
#[inline(never)]
fn mul_limbs(left: &[u64; LIMB_COUNT], right: &[u64; LIMB_COUNT]) -> [u64; LIMB_COUNT] {
    let mut product = Zeroizing::new([0_u64; WIDE_LIMB_COUNT]);
    mul_wide_limbs(left, right, &mut product);
    reduce_wide(&mut product)
}

/// Returns the 512-bit `wide` modulo n; `wide` is consumed as scratch.
///
/// With C = 2^256 - n < 2^129, the folds of `low + high * C` leave values below 2^256 + 2^385,
/// 2^256 + 2^258 and 2^256 + 5 * 2^129, so the last two folds read one high limb and leave a
/// value below 2^256 < 2n, which one subtraction makes canonical.
fn reduce_wide(wide: &mut [u64; WIDE_LIMB_COUNT]) -> [u64; LIMB_COUNT] {
    fold::<FULL_FOLD_ROWS>(wide);
    fold::<FULL_FOLD_ROWS>(wide);
    fold::<1>(wide);
    fold::<1>(wide);
    let [limb0, limb1, limb2, limb3, ..] = *wide;
    let value = Zeroizing::new([limb0, limb1, limb2, limb3]);
    let mut difference = Zeroizing::new([0_u64; LIMB_COUNT]);
    let borrow = subtract_words(&value, &MODULUS, &mut difference);
    timing::select(*difference, *value, choice(borrow ^ 1))
}

/// Replaces `value` by its low four limbs plus its `rows` high limbs times `2^256 - n`.
// reason: const generic row count lets each fold run only its rows and limbs: the Cortex-M33
// KAT runs 0.88 million fewer instructions than with a single runtime count.
fn fold<const ROWS: usize>(value: &mut [u64; WIDE_LIMB_COUNT]) {
    let mut product = Zeroizing::new([0_u64; WIDE_LIMB_COUNT]);
    for (row, high) in value.iter().skip(LIMB_COUNT).take(ROWS).enumerate() {
        let mut carry: u128 = 0;
        // reason: row `row` adds three products from limb `row` on. With M = 2^64 - 1,
        // M * M + M + M = 2^128 - 1, so the carry fits a limb.
        for (slot, factor) in product.iter_mut().skip(row).zip(&COMPLEMENT) {
            let total = u128::from(*high)
                .wrapping_mul(u128::from(*factor))
                .wrapping_add(u128::from(*slot))
                .wrapping_add(carry);
            *slot = cast::truncate_u128_to_u64(total);
            carry = total >> LIMB_BITS;
        }
        // The carry goes to limb `row + 3`, which no earlier row reached.
        if let Some(slot) = product.get_mut(row.wrapping_add(COMPLEMENT.len())) {
            *slot = cast::truncate_u128_to_u64(carry);
        }
    }
    let mut carry: u128 = 0;
    let low_limbs = value.iter().take(LIMB_COUNT).chain(iter::repeat(&0));
    // reason: the products reach `ROWS + 4` limbs and their sum with the low limbs fits them,
    // so the limbs above stay zero and no carry leaves the last. Two limbs and a carry of 0 or 1
    // fit 65 bits.
    for (slot, low) in product.iter_mut().take(ROWS.wrapping_add(LIMB_COUNT)).zip(low_limbs) {
        let total = u128::from(*slot).wrapping_add(u128::from(*low)).wrapping_add(carry);
        *slot = cast::truncate_u128_to_u64(total);
        carry = total >> LIMB_BITS;
    }
    *value = *product;
}

/// Writes `left - right` modulo 2^256 to `difference` and returns the borrow, 0 or 1.
fn subtract_words(
    left: &[u64; LIMB_COUNT],
    right: &[u64; LIMB_COUNT],
    difference: &mut [u64; LIMB_COUNT],
) -> u64 {
    let mut borrow: u64 = 0;
    // reason: the three arrays hold four limbs each.
    for (slot, (minuend, subtrahend)) in difference.iter_mut().zip(left.iter().zip(right)) {
        (*slot, borrow) = subtract_word(*minuend, *subtrahend, borrow);
    }
    borrow
}

/// Returns `minuend - subtrahend - borrow` modulo 2^64 and the next borrow, 0 or 1, for a
/// `borrow` of 0 or 1.
fn subtract_word(minuend: u64, subtrahend: u64, borrow: u64) -> (u64, u64) {
    // The difference biased by 2^64 lies in [0, 2^65), so its high word is 0 or 1.
    let biased = (1_u128 << LIMB_BITS)
        .wrapping_add(u128::from(minuend))
        .wrapping_sub(u128::from(subtrahend))
        .wrapping_sub(u128::from(borrow));
    (
        cast::truncate_u128_to_u64(biased),
        1_u64.wrapping_sub(cast::truncate_u128_to_u64(biased >> LIMB_BITS)),
    )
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

    use super::*;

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
        Scalar::from_limbs(limbs)
    }

    fn n_minus_one() -> Scalar {
        let [low, rest @ ..] = MODULUS;
        let [second, third, fourth] = rest;
        of(&[low.strict_sub(1), second, third, fourth])
    }

    #[test]
    fn the_constants_are_the_order_and_its_derived_values() {
        let mut sum = [0_u64; LIMB_COUNT];
        let mut carry = 0_u128;
        let complement = COMPLEMENT.iter().chain(&[0]);
        // reason: n holds four limbs, and its complement three and a zero.
        let addends = MODULUS.iter().zip(complement);
        // reason: the sum and the addends hold four limbs each.
        for (slot, (order, folded)) in sum.iter_mut().zip(addends) {
            let total = u128::from(*order) + u128::from(*folded) + carry;
            *slot = cast::truncate_u128_to_u64(total);
            carry = total >> LIMB_BITS;
        }
        assert_eq!((sum, carry), ([0; LIMB_COUNT], 1));
        assert_eq!(of(&HALF_PLUS_ONE).add(&of(&HALF_PLUS_ONE)).limbs(), &[1, 0, 0, 0]);
    }

    #[test]
    fn scalar_boundaries() {
        let n_minus_one = n_minus_one();
        let two = of(&[2, 0, 0, 0]);
        let [first, second, third, fourth] = MODULUS;
        let mut wide = [first, second, third, fourth, 0, 0, 0, 0];
        assert_eq!(reduce_wide(&mut wide), [0; LIMB_COUNT]);
        assert_eq!(n_minus_one.add(&Scalar::one()).limbs(), &[0; LIMB_COUNT]);
        assert_eq!(Scalar::zero().sub(&Scalar::one()).limbs(), n_minus_one.limbs());
        assert_eq!(two.mul(&two).limbs(), &[4, 0, 0, 0]);
        assert_eq!(n_minus_one.mul(&n_minus_one).limbs(), &[1, 0, 0, 0]);
        assert_eq!(Scalar::zero().inverse().limbs(), &[0; LIMB_COUNT]);
        assert_eq!(two.mul(&two.inverse()).limbs(), &[1, 0, 0, 0]);
        assert_eq!(Scalar::one().negate().limbs(), n_minus_one.limbs());
        assert_eq!(n_minus_one.low_s().limbs(), &[1, 0, 0, 0]);
        assert_eq!(Scalar::one().low_s().limbs(), &[1, 0, 0, 0]);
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
