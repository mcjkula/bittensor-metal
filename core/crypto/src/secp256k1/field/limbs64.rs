//! Secp256k1 field arithmetic in five 52-bit `u64` limbs (top limb 48 bits) for 64-bit targets
//! and as the portable reference twin.

use bittensor_timing::Choice;

use crate::cast;
use crate::secp256k1::field::{self, FieldArithmetic, FieldCodec, FieldPredicate, FieldSelect};

/// Limbs of a 64-bit field element.
pub(crate) const LIMB_COUNT: usize = 5;

/// Bits of limbs 0 to 3.
pub(crate) const LIMB_BITS: u32 = 52;

/// Bits of the top limb.
const TOP_LIMB_BITS: u32 = 48;

/// Bits of a word that the integer encoding reads.
const WORD_BITS: u32 = 64;

/// Bytes of a word that the integer encoding reads.
const WORD_BYTES: usize = 8;

/// The bit of word 0 where limb 1 starts.
const LIMB1_SHIFT: u32 = LIMB_BITS;

/// The bits of limb 1 in word 0.
const LIMB1_LOW_BITS: u32 = WORD_BITS - LIMB1_SHIFT;

/// The bit of word 1 where limb 2 starts.
const LIMB2_SHIFT: u32 = 2 * LIMB_BITS - WORD_BITS;

/// The bits of limb 2 in word 1.
const LIMB2_LOW_BITS: u32 = WORD_BITS - LIMB2_SHIFT;

/// The bit of word 2 where limb 3 starts.
const LIMB3_SHIFT: u32 = 3 * LIMB_BITS - 2 * WORD_BITS;

/// The bits of limb 3 in word 2.
const LIMB3_LOW_BITS: u32 = WORD_BITS - LIMB3_SHIFT;

/// The bit of word 3 where limb 4 starts.
const LIMB4_SHIFT: u32 = 4 * LIMB_BITS - 3 * WORD_BITS;

/// The mask of a 52-bit limb.
const MASK52: u64 = 0x000F_FFFF_FFFF_FFFF;

/// The mask of the 48-bit top limb.
const MASK48: u64 = 0x0000_FFFF_FFFF_FFFF;

/// `2^256 - p` in 64 bits.
const REDUCTION_U64: u64 = 0x1_0000_03D1;

/// `(2^256 - p) * 2^4` (`R`): limb 5 sits at bit 260, four bits above `2^256`.
const RADIX_REDUCTION: u128 = 0x10_0000_3D10;

/// `p` in limbs.
pub(crate) const MODULUS: [u64; LIMB_COUNT] = [
    0xF_FFFE_FFFF_FC2F,
    0xF_FFFF_FFFF_FFFF,
    0xF_FFFF_FFFF_FFFF,
    0xF_FFFF_FFFF_FFFF,
    0xFFFF_FFFF_FFFF,
];

/// Limb 0 of `16p`, added before a subtraction so no limb underflows for magnitudes up to 15.
const BIAS_LIMB_0: u64 = 16 * MODULUS[0];

/// Limbs 1 to 3 of `16p`.
const BIAS_LIMB_MID: u64 = 16 * MODULUS[1];

/// Limb 4 of `16p`.
const BIAS_LIMB_4: u64 = 16 * MODULUS[4];

/// Returns the element of the 256-bit integer `words`, least significant word first, without
/// reduction.
pub(crate) const fn from_words(words: &[u64; field::WORD_COUNT]) -> [u64; LIMB_COUNT] {
    let [first, second, third, fourth] = *words;
    [
        first & MASK52,
        ((first >> LIMB1_SHIFT) | (second << LIMB1_LOW_BITS)) & MASK52,
        ((second >> LIMB2_SHIFT) | (third << LIMB2_LOW_BITS)) & MASK52,
        ((third >> LIMB3_SHIFT) | (fourth << LIMB3_LOW_BITS)) & MASK52,
        (fourth >> LIMB4_SHIFT) & MASK48,
    ]
}

/// The four words of the big-endian `bytes`, least significant first.
pub(crate) fn words_of(bytes: &[u8; field::ENCODED_BYTES]) -> [u64; field::WORD_COUNT] {
    let mut words = [0_u64; field::WORD_COUNT];
    let (chunks, _) = bytes.as_chunks::<WORD_BYTES>();
    // reason: the four big-endian chunks fill the four words, the last chunk the lowest.
    for (word, chunk) in words.iter_mut().rev().zip(chunks) {
        *word = u64::from_be_bytes(*chunk);
    }
    words
}

impl FieldCodec for [u64; LIMB_COUNT] {
    // laws: unverified -- iterates or splits byte slices via core::slice
    fn decode(bytes: &[u8; field::ENCODED_BYTES]) -> Option<Self> {
        let words = words_of(bytes);
        let mut borrow: u64 = 0;
        // reason: both arrays hold four words.
        for (word, modulus) in words.iter().zip(&field::MODULUS_WORDS) {
            let (_, borrowed) = word.borrowing_sub(*modulus, borrow != 0);
            borrow = u64::from(borrowed);
        }
        if borrow == 0 {
            return None;
        }
        Some(from_words(&words))
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    fn encode(&self) -> [u8; field::ENCODED_BYTES] {
        let words = self.to_words();
        let mut bytes = [0_u8; field::ENCODED_BYTES];
        let (chunks, _) = bytes.as_chunks_mut::<WORD_BYTES>();
        // reason: the four words fill the four big-endian chunks, the lowest word the last.
        for (chunk, word) in chunks.iter_mut().zip(words.iter().rev()) {
            *chunk = word.to_be_bytes();
        }
        bytes
    }

    fn to_words(&self) -> [u64; field::WORD_COUNT] {
        let [limb0, limb1, limb2, limb3, limb4] = self.reduce();
        [
            limb0 | (limb1 << LIMB1_SHIFT),
            (limb1 >> LIMB1_LOW_BITS) | (limb2 << LIMB2_SHIFT),
            (limb2 >> LIMB2_LOW_BITS) | (limb3 << LIMB3_SHIFT),
            (limb3 >> LIMB3_LOW_BITS) | (limb4 << LIMB4_SHIFT),
        ]
    }

    fn reduce(&self) -> Self {
        let [mut t0, mut t1, mut t2, mut t3, mut t4] = *self;
        let x0 = t4 >> TOP_LIMB_BITS;
        t4 &= MASK48;
        t0 = t0.wrapping_add(x0.wrapping_mul(REDUCTION_U64));
        t1 = t1.wrapping_add(t0 >> LIMB_BITS);
        t0 &= MASK52;
        t2 = t2.wrapping_add(t1 >> LIMB_BITS);
        t1 &= MASK52;
        t3 = t3.wrapping_add(t2 >> LIMB_BITS);
        t2 &= MASK52;
        t4 = t4.wrapping_add(t3 >> LIMB_BITS);
        t3 &= MASK52;
        let x1 = t4 >> TOP_LIMB_BITS;
        t4 &= MASK48;
        // Constant-time check for `t >= p` (i.e. `t + (2^256 - p) >= 2^256`).
        let mut quot = t0.wrapping_add(REDUCTION_U64) >> LIMB_BITS;
        quot = t1.wrapping_add(quot) >> LIMB_BITS;
        quot = t2.wrapping_add(quot) >> LIMB_BITS;
        quot = t3.wrapping_add(quot) >> LIMB_BITS;
        quot = t4.wrapping_add(quot) >> TOP_LIMB_BITS;
        let fold = x1 | quot;
        t0 = t0.wrapping_add(fold.wrapping_mul(REDUCTION_U64));
        t1 = t1.wrapping_add(t0 >> LIMB_BITS);
        t0 &= MASK52;
        t2 = t2.wrapping_add(t1 >> LIMB_BITS);
        t1 &= MASK52;
        t3 = t3.wrapping_add(t2 >> LIMB_BITS);
        t2 &= MASK52;
        t4 = t4.wrapping_add(t3 >> LIMB_BITS);
        t3 &= MASK52;
        t4 &= MASK48;
        [t0, t1, t2, t3, t4]
    }
}

impl FieldPredicate for [u64; LIMB_COUNT] {
    // laws: unverified -- uses bittensor_timing constant-time mask and barrier primitives
    fn is_zero(&self) -> bool {
        let [limb0, limb1, limb2, limb3, limb4] = self.reduce();
        bittensor_timing::is_zero_u64(limb0 | limb1 | limb2 | limb3 | limb4)
    }

    // laws: unverified -- uses bittensor_timing constant-time mask and barrier primitives
    fn is_odd(&self) -> bool {
        let [limb0, ..] = self.reduce();
        let [low, ..] = bittensor_timing::opaque_u64(limb0).to_le_bytes();
        bittensor_timing::opaque_predicate(low & 1)
    }
}

impl FieldSelect for [u64; LIMB_COUNT] {
    // laws: unverified -- iterates or splits byte slices via core::slice
    fn is_equivalent(&self, right: &Self) -> bool {
        let left_canonical = self.reduce();
        let right_canonical = right.reduce();
        let mut differing: u64 = 0;
        // reason: both elements hold five limbs.
        for (left_limb, right_limb) in left_canonical.iter().zip(right_canonical.iter()) {
            differing |= left_limb ^ right_limb;
        }
        bittensor_timing::is_zero_u64(differing)
    }

    // laws: unverified -- uses bittensor_timing constant-time mask and barrier primitives
    fn conditional_assign(&self, choice: Choice, target: &mut Self) {
        *target = bittensor_timing::select(*self, *target, choice);
    }
}

impl FieldArithmetic for [u64; LIMB_COUNT] {
    fn add(&self, right: &Self) -> Self {
        let [a0, a1, a2, a3, a4] = *self;
        let [b0, b1, b2, b3, b4] = *right;
        [
            a0.wrapping_add(b0),
            a1.wrapping_add(b1),
            a2.wrapping_add(b2),
            a3.wrapping_add(b3),
            a4.wrapping_add(b4),
        ]
    }

    fn sub(&self, right: &Self) -> Self {
        let [a0, a1, a2, a3, a4] = *self;
        let [b0, b1, b2, b3, b4] = *right;
        let s0 = a0.wrapping_add(BIAS_LIMB_0).wrapping_sub(b0);
        let s1 = a1.wrapping_add(BIAS_LIMB_MID).wrapping_sub(b1).wrapping_add(s0 >> LIMB_BITS);
        let s2 = a2.wrapping_add(BIAS_LIMB_MID).wrapping_sub(b2).wrapping_add(s1 >> LIMB_BITS);
        let s3 = a3.wrapping_add(BIAS_LIMB_MID).wrapping_sub(b3).wrapping_add(s2 >> LIMB_BITS);
        let s4 = a4.wrapping_add(BIAS_LIMB_4).wrapping_sub(b4).wrapping_add(s3 >> LIMB_BITS);
        let top_carry = s4 >> TOP_LIMB_BITS;
        let f0 = (s0 & MASK52).wrapping_add(top_carry.wrapping_mul(REDUCTION_U64));
        let f1 = (s1 & MASK52).wrapping_add(f0 >> LIMB_BITS);
        let f2 = (s2 & MASK52).wrapping_add(f1 >> LIMB_BITS);
        let f3 = (s3 & MASK52).wrapping_add(f2 >> LIMB_BITS);
        let f4 = (s4 & MASK48).wrapping_add(f3 >> LIMB_BITS);
        let extra = f4 >> TOP_LIMB_BITS;
        [
            (f0 & MASK52).wrapping_add(extra.wrapping_mul(REDUCTION_U64)),
            f1 & MASK52,
            f2 & MASK52,
            f3 & MASK52,
            f4 & MASK48,
        ]
    }

    fn negate(&self) -> Self {
        [0_u64; LIMB_COUNT].sub(self)
    }

    // laws: unverified -- multi-limb cryptographic arithmetic exceeds SMT step limit
    fn mul(&self, right: &Self) -> Self {
        let [a0, a1, a2, a3, a4] = *self;
        let [b0, b1, b2, b3, b4] = *right;

        // Column 3 + folded column 8 (a4 * b4).
        let mut hi = wide_mul(a0, b3)
            .wrapping_add(wide_mul(a1, b2))
            .wrapping_add(wide_mul(a2, b1))
            .wrapping_add(wide_mul(a3, b0));
        let mut lo = wide_mul(a4, b4);
        hi = hi.wrapping_add(u128::from(low52(lo)).wrapping_mul(RADIX_REDUCTION));
        lo >>= LIMB_BITS;
        let t3 = low52(hi);
        hi >>= LIMB_BITS;

        // Column 4 + folded carry from column 8.
        let col4_low = hi
            .wrapping_add(wide_mul(a0, b4))
            .wrapping_add(wide_mul(a1, b3))
            .wrapping_add(wide_mul(a2, b2));
        hi = col4_low
            .wrapping_add(wide_mul(a3, b1))
            .wrapping_add(wide_mul(a4, b0))
            .wrapping_add(lo.wrapping_mul(RADIX_REDUCTION));
        let t4_full = low52(hi);
        hi >>= LIMB_BITS;
        let tx = t4_full >> TOP_LIMB_BITS;
        let t4 = t4_full & MASK48;

        // Column 0 + folded column 5 + bits 256..260 of column 4.
        hi = hi
            .wrapping_add(wide_mul(a1, b4))
            .wrapping_add(wide_mul(a2, b3))
            .wrapping_add(wide_mul(a3, b2))
            .wrapping_add(wide_mul(a4, b1));
        lo = wide_mul(a0, b0)
            .wrapping_add(u128::from(low52(hi)).wrapping_mul(RADIX_REDUCTION))
            .wrapping_add(u128::from(tx.wrapping_mul(REDUCTION_U64)));
        hi >>= LIMB_BITS;
        let r0 = low52(lo);
        lo >>= LIMB_BITS;

        // Column 1 + folded column 6.
        hi = hi
            .wrapping_add(wide_mul(a2, b4))
            .wrapping_add(wide_mul(a3, b3))
            .wrapping_add(wide_mul(a4, b2));
        lo = lo
            .wrapping_add(wide_mul(a0, b1))
            .wrapping_add(wide_mul(a1, b0))
            .wrapping_add(u128::from(low52(hi)).wrapping_mul(RADIX_REDUCTION));
        hi >>= LIMB_BITS;
        let r1 = low52(lo);
        lo >>= LIMB_BITS;

        // Column 2 + folded column 7.
        hi = hi.wrapping_add(wide_mul(a3, b4)).wrapping_add(wide_mul(a4, b3));
        lo = lo
            .wrapping_add(wide_mul(a0, b2))
            .wrapping_add(wide_mul(a1, b1))
            .wrapping_add(wide_mul(a2, b0))
            .wrapping_add(u128::from(low52(hi)).wrapping_mul(RADIX_REDUCTION));
        hi >>= LIMB_BITS;
        let r2 = low52(lo);
        lo >>= LIMB_BITS;

        // Merge column 3, column 4, and final bit-256 carry.
        finish_product(r0, r1, r2, t3, t4, lo, hi)
    }

    fn square(&self) -> Self {
        let [a0, a1, a2, a3, a4] = *self;
        let a0_2 = a0 << 1_u32;
        let a1_2 = a1 << 1_u32;
        let a2_2 = a2 << 1_u32;
        let a3_2 = a3 << 1_u32;

        // Column 3 + folded column 8.
        let mut hi = wide_mul(a0_2, a3).wrapping_add(wide_mul(a1_2, a2));
        let mut lo = wide_mul(a4, a4);
        hi = hi.wrapping_add(u128::from(low52(lo)).wrapping_mul(RADIX_REDUCTION));
        lo >>= LIMB_BITS;
        let t3 = low52(hi);
        hi >>= LIMB_BITS;

        // Column 4 + folded carry from column 8.
        hi = hi
            .wrapping_add(wide_mul(a0_2, a4))
            .wrapping_add(wide_mul(a1_2, a3))
            .wrapping_add(wide_mul(a2, a2))
            .wrapping_add(lo.wrapping_mul(RADIX_REDUCTION));
        let t4_full = low52(hi);
        hi >>= LIMB_BITS;
        let tx = t4_full >> TOP_LIMB_BITS;
        let t4 = t4_full & MASK48;

        // Column 0 + folded column 5 + bits 256..260 of column 4.
        hi = hi.wrapping_add(wide_mul(a1_2, a4)).wrapping_add(wide_mul(a2_2, a3));
        lo = wide_mul(a0, a0)
            .wrapping_add(u128::from(low52(hi)).wrapping_mul(RADIX_REDUCTION))
            .wrapping_add(u128::from(tx.wrapping_mul(REDUCTION_U64)));
        hi >>= LIMB_BITS;
        let r0 = low52(lo);
        lo >>= LIMB_BITS;

        // Column 1 + folded column 6.
        hi = hi.wrapping_add(wide_mul(a2_2, a4)).wrapping_add(wide_mul(a3, a3));
        lo = lo
            .wrapping_add(wide_mul(a0_2, a1))
            .wrapping_add(u128::from(low52(hi)).wrapping_mul(RADIX_REDUCTION));
        hi >>= LIMB_BITS;
        let r1 = low52(lo);
        lo >>= LIMB_BITS;

        // Column 2 + folded column 7.
        hi = hi.wrapping_add(wide_mul(a3_2, a4));
        lo = lo
            .wrapping_add(wide_mul(a0_2, a2))
            .wrapping_add(wide_mul(a1, a1))
            .wrapping_add(u128::from(low52(hi)).wrapping_mul(RADIX_REDUCTION));
        hi >>= LIMB_BITS;
        let r2 = low52(lo);
        lo >>= LIMB_BITS;

        finish_product(r0, r1, r2, t3, t4, lo, hi)
    }
}

/// Returns the 128-bit product of two 64-bit limbs.
fn wide_mul(left: u64, right: u64) -> u128 {
    u128::from(left).wrapping_mul(u128::from(right))
}

/// Returns the low 52 bits of `value`.
const fn low52(value: u128) -> u64 {
    cast::truncate_u128_to_u64(value) & MASK52
}

/// Finishes the inline `R`-fold product into a strict magnitude-1 5x52-bit element.
fn finish_product(
    r0: u64,
    r1: u64,
    r2: u64,
    t3: u64,
    t4: u64,
    c_in: u128,
    d_in: u128,
) -> [u64; LIMB_COUNT] {
    let mut col3 =
        c_in.wrapping_add(u128::from(t3)).wrapping_add(d_in.wrapping_mul(RADIX_REDUCTION));
    let r3 = low52(col3);
    col3 >>= LIMB_BITS;
    let total4 = cast::truncate_u128_to_u64(col3).wrapping_add(t4);
    let r4 = total4 & MASK48;
    let top_carry = total4 >> TOP_LIMB_BITS;
    let f0 = r0.wrapping_add(top_carry.wrapping_mul(REDUCTION_U64));
    let f1 = r1.wrapping_add(f0 >> LIMB_BITS);
    let f2 = r2.wrapping_add(f1 >> LIMB_BITS);
    let f3 = r3.wrapping_add(f2 >> LIMB_BITS);
    let f4 = r4.wrapping_add(f3 >> LIMB_BITS);
    [f0 & MASK52, f1 & MASK52, f2 & MASK52, f3 & MASK52, f4]
}
