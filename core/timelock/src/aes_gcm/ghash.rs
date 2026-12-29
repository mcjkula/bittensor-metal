//! GHASH of NIST SP 800-38D, by carry-less multiplication built from integer multiplications
//! whose carries fall into holes of the operands.

use bittensor_crypto::wipe::SecretBytes;
use zeroize::{Zeroize, Zeroizing};

use crate::aes_gcm::aes;
use crate::cast;

/// Hole-separated bit lanes per word.
const SPREAD_LANES: usize = 4;

/// Karatsuba parts of one 64-bit half (`low`, `high`, and `low ^ high`).
const KARATSUBA_PARTS: usize = 3;

/// Bits of half a 128-bit word.
const HALF_BITS: u32 = u64::BITS;

/// Bits of half a 64-bit word.
const QUARTER_BITS: u32 = u32::BITS;

/// The shift of the top bit of a 128-bit word to the lowest bit.
const TOP_BIT_SHIFT: u32 = u128::BITS - 1;

/// The reduction of the hash key times x: the GCM polynomial in the reflected bit order.
const HASH_KEY_REDUCTION: u128 = (0xC2 << 120) | 1;

/// Bit positions of the three nonzero terms in `(1 << 121) | (1 << 126) | (1 << 127)` shifted
/// down by 64 bits.
const REDUCTION_SHIFT_0: u32 = 57;
/// Second term shift of the reflected GCM reduction polynomial.
const REDUCTION_SHIFT_1: u32 = 62;
/// Third term shift of the reflected GCM reduction polynomial.
const REDUCTION_SHIFT_2: u32 = 63;

/// The bits 0, 4, 8, ... of a 64-bit word, then shifted by one, two and three.
const SPREAD_64: [u64; SPREAD_LANES] =
    [0x1111_1111_1111_1111, 0x2222_2222_2222_2222, 0x4444_4444_4444_4444, 0x8888_8888_8888_8888];

/// The masks of [`SPREAD_64`] without their lowest nibble, whose bits [`low_nibble`] multiplies.
const SPREAD_64_HIGH: [u64; SPREAD_LANES] =
    [0x1111_1111_1111_1110, 0x2222_2222_2222_2220, 0x4444_4444_4444_4440, 0x8888_8888_8888_8880];

/// The masks of [`SPREAD_64`] widened to 128 bits.
const SPREAD_128: [u128; SPREAD_LANES] = [
    0x1111_1111_1111_1111_1111_1111_1111_1111,
    0x2222_2222_2222_2222_2222_2222_2222_2222,
    0x4444_4444_4444_4444_4444_4444_4444_4444,
    0x8888_8888_8888_8888_8888_8888_8888_8888,
];

/// The masks of [`SPREAD_64`] narrowed to 32 bits.
const SPREAD_32: [u32; SPREAD_LANES] = [0x1111_1111, 0x2222_2222, 0x4444_4444, 0x8888_8888];

/// The shift of the second bit of the lowest nibble.
const SECOND_BIT: u32 = 1;

/// The shift of the third bit of the lowest nibble.
const THIRD_BIT: u32 = 2;

/// The shift of the fourth bit of the lowest nibble.
const FOURTH_BIT: u32 = 3;

/// The shift that turns a length in bytes into a length in bits.
const BITS_PER_BYTE_SHIFT: u32 = 3;

/// Target-specific carry-less multiplier over a precomputed hash key `H * x`.
trait Multiplier: Zeroize {
    /// Zeroed precomputed key.
    const EMPTY: Self;

    /// Precomputes the hole-masked words of `hash_key = H * x`.
    fn from_hash_key(hash_key: u128) -> Self;

    /// Computes the 128-bit carry-less product of `left` with this key.
    fn multiply(&self, left: u128) -> Product;
}

/// Precomputed hole-masked 64-bit key halves of `H * x` on 64-bit targets.
struct WideKey {
    /// Low 64 bits of `H * x`.
    low: u64,
    /// High 64 bits of `H * x`.
    high: u64,
    /// `low ^ high` for Karatsuba middle product.
    mid: u64,
    /// Hole-masked lanes of `low`.
    low_spread: [u64; SPREAD_LANES],
    /// Hole-masked lanes of `high`.
    high_spread: [u64; SPREAD_LANES],
    /// Hole-masked lanes of `mid`.
    mid_spread: [u64; SPREAD_LANES],
}

/// Precomputed hole-masked 32-bit key quarters of `H * x` on 32-bit targets.
struct NarrowKey {
    /// `[lo, hi, lo ^ hi]` spread tables for the low 64-bit half of `H * x`.
    low: [[u32; SPREAD_LANES]; KARATSUBA_PARTS],
    /// `[lo, hi, lo ^ hi]` spread tables for the high 64-bit half of `H * x`.
    high: [[u32; SPREAD_LANES]; KARATSUBA_PARTS],
    /// `[lo, hi, lo ^ hi]` spread tables for `low ^ high` of `H * x`.
    mid: [[u32; SPREAD_LANES]; KARATSUBA_PARTS],
}

impl Multiplier for WideKey {
    const EMPTY: Self = Self {
        low: 0,
        high: 0,
        mid: 0,
        low_spread: [0; SPREAD_LANES],
        high_spread: [0; SPREAD_LANES],
        mid_spread: [0; SPREAD_LANES],
    };

    // laws: unverified -- maps fixed arrays through core::array::map raw pointers
    fn from_hash_key(hash_key: u128) -> Self {
        let low = cast::truncate_u128_to_u64(hash_key);
        let high = high_half(hash_key);
        let mid = low ^ high;
        Self {
            low,
            high,
            mid,
            low_spread: spread_64(low),
            high_spread: spread_64(high),
            mid_spread: spread_64(mid),
        }
    }

    // laws: unverified -- maps fixed arrays through core::array::map raw pointers
    fn multiply(&self, left: u128) -> Product {
        let left_low = cast::truncate_u128_to_u64(left);
        let left_high = high_half(left);
        let low = clmul64_precomputed(left_low, self.low, &self.low_spread);
        let high = clmul64_precomputed(left_high, self.high, &self.high_spread);
        let middle =
            clmul64_precomputed(left_low ^ left_high, self.mid, &self.mid_spread) ^ low ^ high;
        Product { high, low, middle }
    }
}

impl Zeroize for WideKey {
    // laws: unverified -- wipes precomputed GHASH key words via foreign zeroize crate
    fn zeroize(&mut self) {
        self.low.zeroize();
        self.high.zeroize();
        self.mid.zeroize();
        self.low_spread.zeroize();
        self.high_spread.zeroize();
        self.mid_spread.zeroize();
    }
}

impl Multiplier for NarrowKey {
    const EMPTY: Self = Self {
        low: [[0; SPREAD_LANES]; KARATSUBA_PARTS],
        high: [[0; SPREAD_LANES]; KARATSUBA_PARTS],
        mid: [[0; SPREAD_LANES]; KARATSUBA_PARTS],
    };

    // laws: unverified -- maps fixed arrays through core::array::map raw pointers
    fn from_hash_key(hash_key: u128) -> Self {
        let low = cast::truncate_u128_to_u64(hash_key);
        let high = high_half(hash_key);
        let mid = low ^ high;
        Self { low: spread_64_as_32(low), high: spread_64_as_32(high), mid: spread_64_as_32(mid) }
    }

    // laws: unverified -- maps fixed arrays through core::array::map raw pointers
    fn multiply(&self, left: u128) -> Product {
        let left_low = cast::truncate_u128_to_u64(left);
        let left_high = high_half(left);
        let low = clmul64_from32_precomputed(left_low, &self.low);
        let high = clmul64_from32_precomputed(left_high, &self.high);
        let middle = clmul64_from32_precomputed(left_low ^ left_high, &self.mid) ^ low ^ high;
        Product { high, low, middle }
    }
}

impl Zeroize for NarrowKey {
    // laws: unverified -- wipes precomputed GHASH key words via foreign zeroize crate
    fn zeroize(&mut self) {
        self.low.zeroize();
        self.high.zeroize();
        self.mid.zeroize();
    }
}

/// Active precomputed key representation on 64-bit targets.
#[cfg(target_pointer_width = "64")]
struct PrecomputedKey(WideKey);

#[cfg(target_pointer_width = "64")]
impl Multiplier for PrecomputedKey {
    const EMPTY: Self = Self(WideKey::EMPTY);

    // laws: unverified -- delegates GHASH key expansion using core::array::map raw pointers
    fn from_hash_key(hash_key: u128) -> Self {
        Self(WideKey::from_hash_key(hash_key))
    }

    // laws: unverified -- delegates GHASH carry-less multiply using core::array::map raw pointers
    fn multiply(&self, left: u128) -> Product {
        self.0.multiply(left)
    }
}

/// Active precomputed key representation on 32-bit targets.
#[cfg(not(target_pointer_width = "64"))]
struct PrecomputedKey(NarrowKey);

#[cfg(not(target_pointer_width = "64"))]
impl Multiplier for PrecomputedKey {
    const EMPTY: Self = Self(NarrowKey::EMPTY);

    // laws: unverified -- delegates GHASH key expansion using core::array::map raw pointers
    fn from_hash_key(hash_key: u128) -> Self {
        Self(NarrowKey::from_hash_key(hash_key))
    }

    // laws: unverified -- delegates GHASH carry-less multiply using core::array::map raw pointers
    fn multiply(&self, left: u128) -> Product {
        self.0.multiply(left)
    }
}

impl Zeroize for PrecomputedKey {
    // laws: unverified -- wipes precomputed GHASH key words via foreign zeroize crate
    fn zeroize(&mut self) {
        self.0.zeroize();
    }
}

const _: (WideKey, NarrowKey) = (WideKey::EMPTY, NarrowKey::EMPTY);

/// The hash key and the accumulator of one GHASH computation.
///
/// It is secret; its owner wipes it.
pub(crate) struct Ghash {
    /// The precomputed hole-masked hash key `H * x` in reflected bit order.
    key: PrecomputedKey,
    /// The running hash.
    accumulator: u128,
}

/// The product of two 128-bit polynomials as three Karatsuba parts.
struct Product {
    /// The product of the high halves.
    high: u128,
    /// The product of the low halves.
    low: u128,
    /// The middle term: the product of the sums of the halves, minus the other two.
    middle: u128,
}

impl Ghash {
    /// The zero state, to be written in its place.
    pub(crate) const EMPTY: Self = Self { key: PrecomputedKey::EMPTY, accumulator: 0 };

    /// Exclusive-ors the hash into `output`.
    pub(crate) const fn xor_final(&self, output: &mut [u8; aes::BLOCK_BYTES]) {
        let value = u128::from_be_bytes(*output) ^ self.accumulator;
        *output = value.to_be_bytes();
    }

    /// Starts a computation under `hash_key`, the encryption of the zero block.
    // reason: kept out of line as a barrier so that the key derivation stays its own arithmetic
    // boundary.
    #[inline(never)]
    pub(crate) fn initialize(&mut self, hash_key: &SecretBytes<{ aes::BLOCK_BYTES }>) {
        let mut shifted = Zeroizing::new(u128::from_be_bytes(*hash_key.expose_secret()));
        // reason: right-shift by 127 yields 0 or 1; wrapping_neg produces an all-zeros or all-ones mask.
        let reduction =
            Zeroizing::new(HASH_KEY_REDUCTION & (*shifted >> TOP_BIT_SHIFT).wrapping_neg());
        *shifted = (*shifted << 1_u32) ^ *reduction;
        self.key = PrecomputedKey::from_hash_key(*shifted);
        self.accumulator = 0;
    }

    /// Absorbs `input`, its last block padded with zeros.
    pub(crate) fn absorb_padded(&mut self, input: &[u8]) {
        let (blocks, tail) = input.as_chunks::<{ aes::BLOCK_BYTES }>();
        for block in blocks {
            self.absorb(*block);
        }
        if !tail.is_empty() {
            let mut block = Zeroizing::new(SecretBytes::<{ aes::BLOCK_BYTES }>::ZERO);
            // reason: the tail is shorter than a block and bounds the copy.
            for (byte, value) in block.expose_secret_mut().iter_mut().zip(tail) {
                *byte = *value;
            }
            self.absorb(*block.expose_secret());
        }
    }

    /// Absorbs the length block of a message of `len` bytes with no associated data.
    pub(crate) fn absorb_length(&mut self, len: usize) {
        let mut block = Zeroizing::new(SecretBytes::<{ aes::BLOCK_BYTES }>::ZERO);
        let lengths = u128::from(cast::widen_usize_to_u64(len) << BITS_PER_BYTE_SHIFT);
        *block.expose_secret_mut() = lengths.to_be_bytes();
        self.absorb(*block.expose_secret());
    }

    /// Absorbs one block.
    ///
    /// The updated accumulator passes through [`opaque_u128`] so the optimizer computes each
    /// product from opaque words as written.
    fn absorb(&mut self, block: [u8; aes::BLOCK_BYTES]) {
        let value = self.accumulator ^ u128::from_be_bytes(block);
        let product = self.key.multiply(value);
        self.accumulator = opaque_u128(reduce(&product));
    }
}

impl Zeroize for Ghash {
    // laws: unverified -- wipes GHASH key and accumulator via foreign zeroize crate
    fn zeroize(&mut self) {
        self.key.zeroize();
        self.accumulator.zeroize();
    }
}

/// `value` after the barrier of `timing`, one half at a time.
fn opaque_u128(value: u128) -> u128 {
    let low = bittensor_timing::opaque_u64(cast::truncate_u128_to_u64(value));
    let high = bittensor_timing::opaque_u64(high_half(value));
    (u128::from(high) << HALF_BITS) | u128::from(low)
}

/// The high 64 bits of `value`.
const fn high_half(value: u128) -> u64 {
    cast::truncate_u128_to_u64(value >> HALF_BITS)
}

/// Masks `word` into four hole-separated 64-bit lanes.
fn spread_64(word: u64) -> [u64; SPREAD_LANES] {
    SPREAD_64.map(|mask| word & mask)
}

/// Masks `word` into four hole-separated 32-bit lanes for its low, high, and XOR halves.
fn spread_64_as_32(word: u64) -> [[u32; SPREAD_LANES]; KARATSUBA_PARTS] {
    let lo = cast::truncate_u64_to_u32(word);
    let hi = cast::truncate_u64_to_u32(word >> QUARTER_BITS);
    let mid = lo ^ hi;
    [
        SPREAD_32.map(|mask| lo & mask),
        SPREAD_32.map(|mask| hi & mask),
        SPREAD_32.map(|mask| mid & mask),
    ]
}

/// Carry-less product of `left` with pre-spread `right`.
fn clmul64_precomputed(left: u64, right: u64, right_spread: &[u64; SPREAD_LANES]) -> u128 {
    let [a0, a1, a2, a3] = SPREAD_64_HIGH.map(|mask| left & mask);
    let [b0, b1, b2, b3] = *right_spread;
    let z0 = product(a0, b0) ^ product(a1, b3) ^ product(a2, b2) ^ product(a3, b1);
    let z1 = product(a0, b1) ^ product(a1, b0) ^ product(a2, b3) ^ product(a3, b2);
    let z2 = product(a0, b2) ^ product(a1, b1) ^ product(a2, b0) ^ product(a3, b3);
    let z3 = product(a0, b3) ^ product(a1, b2) ^ product(a2, b1) ^ product(a3, b0);
    let [m0, m1, m2, m3] = SPREAD_128;
    (z0 & m0) ^ (z1 & m1) ^ (z2 & m2) ^ (z3 & m3) ^ low_nibble(left, right)
}

/// The carry-less product of the lowest nibble of `left` with `right`, bit by bit under a mask.
fn low_nibble(left: u64, right: u64) -> u128 {
    // reason: bit & 1 is 0 or 1; wrapping_neg produces an all-zeros or all-ones mask.
    let first = u128::from((left & 1).wrapping_neg() & right);
    let second = u128::from(((left >> SECOND_BIT) & 1).wrapping_neg() & right) << SECOND_BIT;
    let third = u128::from(((left >> THIRD_BIT) & 1).wrapping_neg() & right) << THIRD_BIT;
    let fourth = u128::from(((left >> FOURTH_BIT) & 1).wrapping_neg() & right) << FOURTH_BIT;
    first ^ second ^ third ^ fourth
}

/// Carry-less 64-bit product by Karatsuba over 32-bit halves with pre-spread right operand.
fn clmul64_from32_precomputed(
    left: u64,
    right_spread: &[[u32; SPREAD_LANES]; KARATSUBA_PARTS],
) -> u128 {
    let a0 = cast::truncate_u64_to_u32(left);
    let a1 = cast::truncate_u64_to_u32(left >> QUARTER_BITS);
    let [b0, b1, bm] = right_spread;
    let low = clmul32_precomputed(a0, *b0);
    let high = clmul32_precomputed(a1, *b1);
    let middle = clmul32_precomputed(a0 ^ a1, *bm) ^ low ^ high;
    u128::from(low ^ (middle << QUARTER_BITS))
        | (u128::from(high ^ (middle >> QUARTER_BITS)) << HALF_BITS)
}

/// Carry-less 32-bit product with pre-spread right operand; no carry passes bit 63.
fn clmul32_precomputed(left: u32, right_spread: [u32; SPREAD_LANES]) -> u64 {
    let [a0, a1, a2, a3] = SPREAD_32.map(|mask| u64::from(left & mask));
    let [b0, b1, b2, b3] = right_spread.map(u64::from);
    // reason: each factor is below 2^32, so no 64-bit product wraps.
    let z0 = a0.wrapping_mul(b0) ^ a1.wrapping_mul(b3) ^ a2.wrapping_mul(b2) ^ a3.wrapping_mul(b1);
    let z1 = a0.wrapping_mul(b1) ^ a1.wrapping_mul(b0) ^ a2.wrapping_mul(b3) ^ a3.wrapping_mul(b2);
    let z2 = a0.wrapping_mul(b2) ^ a1.wrapping_mul(b1) ^ a2.wrapping_mul(b0) ^ a3.wrapping_mul(b3);
    let z3 = a0.wrapping_mul(b3) ^ a1.wrapping_mul(b2) ^ a2.wrapping_mul(b1) ^ a3.wrapping_mul(b0);
    let [m0, m1, m2, m3] = SPREAD_64;
    (z0 & m0) ^ (z1 & m1) ^ (z2 & m2) ^ (z3 & m3)
}

/// The 128-bit product of `left` and `right`.
fn product(left: u64, right: u64) -> u128 {
    // reason: each factor is below 2^64, so the product is below 2^128 and never wraps.
    u128::from(left).wrapping_mul(u128::from(right))
}

/// Carry-less product of `word` with `(1 << 57) | (1 << 62) | (1 << 63)` in three shifts and two
/// XORs (no integer multiplications).
fn clmul_reduction(word: u64) -> u128 {
    let wide = u128::from(word);
    (wide << REDUCTION_SHIFT_0) ^ (wide << REDUCTION_SHIFT_1) ^ (wide << REDUCTION_SHIFT_2)
}

/// Reduces `product` modulo the GCM polynomial in the reflected bit order.
fn reduce(product: &Product) -> u128 {
    let high = product.high ^ (product.middle >> HALF_BITS);
    let low = product.low ^ (product.middle << HALF_BITS);
    let first = clmul_reduction(cast::truncate_u128_to_u64(low));
    let folded = low.rotate_left(HALF_BITS) ^ first;
    let second = clmul_reduction(cast::truncate_u128_to_u64(folded));
    folded.rotate_left(HALF_BITS) ^ second ^ high
}

#[cfg(test)]
mod tests {
    use testing::SplitMix64;

    use super::*;

    /// The reduction polynomial of the product, `(1 << 121) | (1 << 126) | (1 << 127)` shifted down
    /// by 64 bits.
    const PRODUCT_REDUCTION: u64 =
        (1 << REDUCTION_SHIFT_0) | (1 << REDUCTION_SHIFT_1) | (1 << REDUCTION_SHIFT_2);

    /// The carry-less product of `left` and `right`, one bit of `left` at a time.
    fn clmul64_by_bits(left: u64, right: u64) -> u128 {
        let mut result = 0_u128;
        for bit in 0..u64::BITS {
            if left.unbounded_shr(bit) & 1 == 1 {
                result ^= u128::from(right).unbounded_shl(bit);
            }
        }
        result
    }

    #[test]
    fn clmul64_matches_the_product_bit_by_bit() {
        let mut random = SplitMix64::new(0x4748_4153_4843_4C31);
        for _ in 0_u32..2_000 {
            let left = random.draw();
            let right = random.draw();
            let spread = spread_64(right);
            assert_eq!(
                clmul64_precomputed(left, right, &spread),
                clmul64_by_bits(left, right),
                "{left:#x} {right:#x}"
            );
        }
        for (left, right) in [(u64::MAX, u64::MAX), (0, u64::MAX), (1, 1), (0xF, u64::MAX)] {
            let spread = spread_64(right);
            assert_eq!(
                clmul64_precomputed(left, right, &spread),
                clmul64_by_bits(left, right),
                "{left:#x} {right:#x}"
            );
        }
    }

    #[test]
    fn the_32_bit_product_agrees_with_the_64_bit_product() {
        let mut random = SplitMix64::new(0x4748_4153_4843_4C32);
        for _ in 0_u32..2_000 {
            let left = random.draw();
            let right = random.draw();
            let spread = spread_64_as_32(right);
            assert_eq!(
                clmul64_from32_precomputed(left, &spread),
                clmul64_by_bits(left, right),
                "{left:#x} {right:#x}"
            );
        }
        let spread = spread_64_as_32(u64::MAX);
        assert_eq!(
            clmul64_from32_precomputed(u64::MAX, &spread),
            clmul64_by_bits(u64::MAX, u64::MAX)
        );
    }

    #[test]
    fn shift_xor_reduction_matches_clmul64_by_bits() {
        let mut random = SplitMix64::new(0x4748_4153_4843_4C33);
        for _ in 0_u32..2_000 {
            let word = random.draw();
            assert_eq!(clmul_reduction(word), clmul64_by_bits(word, PRODUCT_REDUCTION));
        }
        for word in [0, 1, 1 << 63_u32, u64::MAX] {
            assert_eq!(clmul_reduction(word), clmul64_by_bits(word, PRODUCT_REDUCTION));
        }
    }

    #[test]
    fn reduction_and_mask_constants_match_polynomial() {
        assert_eq!(
            u128::from(PRODUCT_REDUCTION),
            ((1_u128 << 121_u32) | (1_u128 << 126_u32) | (1_u128 << 127_u32)) >> 64_u32
        );
        assert_eq!(SPREAD_64_HIGH, SPREAD_64.map(|mask| mask & !0xF));
        assert_eq!(SPREAD_32.map(u64::from), SPREAD_64.map(|mask| mask & 0xFFFF_FFFF));
        assert_eq!(
            SPREAD_128.map(cast::truncate_u128_to_u64),
            SPREAD_64,
            "the low halves repeat the 64-bit masks"
        );
    }

    #[test]
    fn opaque_u128_returns_the_value() {
        let value = 0x0123_4567_89AB_CDEF_FEDC_BA98_7654_3210;
        assert_eq!(opaque_u128(value), value);
    }
}
