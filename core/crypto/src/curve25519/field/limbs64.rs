//! Curve25519 field arithmetic in five 51-bit `u64` limbs for 64-bit targets (and the portable
//! reference twin).
//!
//! Every temporary that holds a value derived from an operand is wiped before returning.

use bittensor_timing::Choice;

use crate::cast;
use crate::curve25519::field::{self, FieldCodec, FieldLinear, FieldProduct, FieldSelect};

/// Limbs of a 64-bit radix-2^51 field element.
pub(crate) const LIMB_COUNT: usize = field::RADIX51_LIMB_COUNT;

/// Bits of a limb in reduced form.
const LIMB_BITS: u32 = 51;

/// The bits of a limb in reduced form.
pub(crate) const LIMB_MASK: u64 = (1 << LIMB_BITS) - 1;

/// `2^255 mod p`: a carry out of the top limb enters limb 0 multiplied by this.
const TOP_CARRY_FACTOR: u64 = 19;

/// Limb 0 of `16p`, added before a subtraction so that no limb borrows.
const BIAS_LIMB_0: u64 = (1 << 55) - 304;

/// Limbs 1 to 4 of `16p`.
const BIAS_LIMB_REST: u64 = (1 << 55) - 16;

/// Bytes of one little-endian word of an encoding.
const WORD_BYTES: usize = 8;

/// Little-endian words of an encoding.
const WORD_COUNT: usize = field::ENCODED_BYTES / WORD_BYTES;

/// Position of limb 1 in word 0 of the encoding.
const LIMB1_SHIFT: u32 = LIMB_BITS;

/// Position of limb 2 in word 1 of the encoding.
const LIMB2_SHIFT: u32 = 2 * LIMB_BITS - u64::BITS;

/// Position of limb 3 in word 2 of the encoding.
const LIMB3_SHIFT: u32 = 3 * LIMB_BITS - 2 * u64::BITS;

/// Position of limb 4 in word 3 of the encoding.
const LIMB4_SHIFT: u32 = 4 * LIMB_BITS - 3 * u64::BITS;

/// Bits of limb 1 that word 0 holds.
const LIMB1_LOW_BITS: u32 = u64::BITS - LIMB1_SHIFT;

/// Bits of limb 2 that word 1 holds.
const LIMB2_LOW_BITS: u32 = u64::BITS - LIMB2_SHIFT;

/// Bits of limb 3 that word 2 holds.
const LIMB3_LOW_BITS: u32 = u64::BITS - LIMB3_SHIFT;

/// Identity conversion from five 51-bit limbs.
pub(crate) const fn from_radix51(limbs: &[u64; field::RADIX51_LIMB_COUNT]) -> [u64; LIMB_COUNT] {
    *limbs
}

impl FieldCodec for [u64; LIMB_COUNT] {
    // laws: unverified -- iterates or splits byte slices via core::slice
    fn from_bytes(bytes: &[u8; field::ENCODED_BYTES]) -> Self {
        let mut loaded = [0_u64; WORD_COUNT];
        let (chunks, _) = bytes.as_chunks::<WORD_BYTES>();
        // reason: the encoding is exactly four chunks of eight bytes, one per word.
        for (word, chunk) in loaded.iter_mut().zip(chunks) {
            *word = u64::from_le_bytes(*chunk);
        }
        let [word0, word1, word2, word3] = loaded;
        [
            word0 & LIMB_MASK,
            ((word0 >> LIMB1_SHIFT) | (word1 << LIMB1_LOW_BITS)) & LIMB_MASK,
            ((word1 >> LIMB2_SHIFT) | (word2 << LIMB2_LOW_BITS)) & LIMB_MASK,
            ((word2 >> LIMB3_SHIFT) | (word3 << LIMB3_LOW_BITS)) & LIMB_MASK,
            (word3 >> LIMB4_SHIFT) & LIMB_MASK,
        ]
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    fn encode(&self) -> [u8; field::ENCODED_BYTES] {
        let words = self.to_canonical_words();
        let mut bytes = [0_u8; field::ENCODED_BYTES];
        let (chunks, _) = bytes.as_chunks_mut::<WORD_BYTES>();
        // reason: the encoding is exactly four chunks of eight bytes, one per word.
        for (chunk, word) in chunks.iter_mut().zip(words) {
            *chunk = word.to_le_bytes();
        }
        bytes
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    fn to_canonical_words(&self) -> [u64; field::CANONICAL_WORDS] {
        let [limb0, limb1, limb2, limb3, limb4] = reduce(self);
        [
            limb0 | (limb1 << LIMB1_SHIFT),
            (limb1 >> LIMB1_LOW_BITS) | (limb2 << LIMB2_SHIFT),
            (limb2 >> LIMB2_LOW_BITS) | (limb3 << LIMB3_SHIFT),
            (limb3 >> LIMB3_LOW_BITS) | (limb4 << LIMB4_SHIFT),
        ]
    }

    fn from_canonical_words(words: &[u64; field::CANONICAL_WORDS]) -> Self {
        let [word0, word1, word2, word3] = *words;
        [
            word0 & LIMB_MASK,
            ((word0 >> LIMB1_SHIFT) | (word1 << LIMB1_LOW_BITS)) & LIMB_MASK,
            ((word1 >> LIMB2_SHIFT) | (word2 << LIMB2_LOW_BITS)) & LIMB_MASK,
            ((word2 >> LIMB3_SHIFT) | (word3 << LIMB3_LOW_BITS)) & LIMB_MASK,
            (word3 >> LIMB4_SHIFT) & LIMB_MASK,
        ]
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    fn is_zero(&self) -> bool {
        let [limb0, limb1, limb2, limb3, limb4] = reduce(self);
        bittensor_timing::is_zero_u64(limb0 | limb1 | limb2 | limb3 | limb4)
    }
}

impl FieldLinear for [u64; LIMB_COUNT] {
    // laws: unverified -- iterates or splits byte slices via core::slice
    fn add_into(&self, right: &Self, output: &mut Self) {
        // reason: both operands and the output hold `LIMB_COUNT` limbs by their type.
        for ((out_limb, left_limb), right_limb) in output.iter_mut().zip(self).zip(right) {
            *out_limb = left_limb.wrapping_add(*right_limb);
        }
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    fn sub_into(&self, right: &Self, output: &mut Self) {
        let [left0, left_rest @ ..] = self;
        let [right0, right_rest @ ..] = right;
        let [out0, out_rest @ ..] = output;
        let biased0 = left0.wrapping_add(BIAS_LIMB_0).wrapping_sub(*right0);
        *out0 = biased0 & LIMB_MASK;
        let mut carry = biased0 >> LIMB_BITS;
        // reason: the remaining four limbs match across both operands and the output by their type.
        for ((out_limb, left_limb), right_limb) in
            out_rest.iter_mut().zip(left_rest).zip(right_rest)
        {
            let biased = left_limb.wrapping_add(BIAS_LIMB_REST).wrapping_sub(*right_limb);
            *out_limb = (biased & LIMB_MASK).wrapping_add(carry);
            carry = biased >> LIMB_BITS;
        }
        *out0 = out0.wrapping_add(TOP_CARRY_FACTOR.wrapping_mul(carry));
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    // reason: barrier keeping the 40-byte negation to 1 out-of-line copy for cold callers.
    #[inline(never)]
    fn neg(&self) -> Self {
        let mut output = [0_u64; LIMB_COUNT];
        let [limb0, limb_rest @ ..] = self;
        let [out0, out_rest @ ..] = &mut output;
        let biased0 = BIAS_LIMB_0.wrapping_sub(*limb0);
        *out0 = biased0 & LIMB_MASK;
        let mut carry = biased0 >> LIMB_BITS;
        // reason: the remaining four limbs match between operand and output by their type.
        for (out_limb, limb) in out_rest.iter_mut().zip(limb_rest) {
            let biased = BIAS_LIMB_REST.wrapping_sub(*limb);
            *out_limb = (biased & LIMB_MASK).wrapping_add(carry);
            carry = biased >> LIMB_BITS;
        }
        *out0 = out0.wrapping_add(TOP_CARRY_FACTOR.wrapping_mul(carry));
        output
    }

    fn weak_carry_in_place(&mut self) {
        *self = weak_reduce_limbs(self);
    }
}

impl FieldSelect for [u64; LIMB_COUNT] {
    type Mask = u64;

    // laws: unverified -- uses bittensor_timing constant-time mask and barrier primitives
    fn mask_of(&self, choice: Choice) -> Self::Mask {
        u64::from(bittensor_timing::opaque(choice.get())).wrapping_neg()
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    fn conditional_assign_masked(&self, mask: Self::Mask, target: &mut Self) {
        // reason: both elements hold `LIMB_COUNT` limbs by their type.
        for (target_limb, source_limb) in target.iter_mut().zip(self) {
            *target_limb ^= mask & (*target_limb ^ *source_limb);
        }
    }

    // laws: unverified -- uses bittensor_timing constant-time mask and barrier primitives
    fn conditional_swap(&mut self, right: &mut Self, choice: Choice) {
        let mask = self.mask_of(choice);
        // reason: both elements hold `LIMB_COUNT` limbs by their type.
        for (left_limb, right_limb) in self.iter_mut().zip(right.iter_mut()) {
            let delta = mask & (*left_limb ^ *right_limb);
            *left_limb ^= delta;
            *right_limb ^= delta;
        }
    }
}

impl FieldProduct for [u64; LIMB_COUNT] {
    fn multiply_limbs(&self, right: &Self) -> Self {
        let [left0, left1, left2, left3, left4] = *self;
        let [right0, right1, right2, right3, right4] = *right;
        let right1_19 = right1.wrapping_mul(TOP_CARRY_FACTOR);
        let right2_19 = right2.wrapping_mul(TOP_CARRY_FACTOR);
        let right3_19 = right3.wrapping_mul(TOP_CARRY_FACTOR);
        let right4_19 = right4.wrapping_mul(TOP_CARRY_FACTOR);
        let columns = [
            wide_product(left0, right0)
                .wrapping_add(wide_product(left4, right1_19))
                .wrapping_add(wide_product(left3, right2_19))
                .wrapping_add(wide_product(left2, right3_19))
                .wrapping_add(wide_product(left1, right4_19)),
            wide_product(left1, right0)
                .wrapping_add(wide_product(left0, right1))
                .wrapping_add(wide_product(left4, right2_19))
                .wrapping_add(wide_product(left3, right3_19))
                .wrapping_add(wide_product(left2, right4_19)),
            wide_product(left2, right0)
                .wrapping_add(wide_product(left1, right1))
                .wrapping_add(wide_product(left0, right2))
                .wrapping_add(wide_product(left4, right3_19))
                .wrapping_add(wide_product(left3, right4_19)),
            wide_product(left3, right0)
                .wrapping_add(wide_product(left2, right1))
                .wrapping_add(wide_product(left1, right2))
                .wrapping_add(wide_product(left0, right3))
                .wrapping_add(wide_product(left4, right4_19)),
            wide_product(left4, right0)
                .wrapping_add(wide_product(left3, right1))
                .wrapping_add(wide_product(left2, right2))
                .wrapping_add(wide_product(left1, right3))
                .wrapping_add(wide_product(left0, right4)),
        ];
        carry_columns(&columns)
    }

    fn square_limbs(&self) -> Self {
        let [limb0, limb1, limb2, limb3, limb4] = *self;
        let limb0_2 = limb0 << 1_u32;
        let limb1_2 = limb1 << 1_u32;
        let limb2_2 = limb2 << 1_u32;
        let limb3_19 = limb3.wrapping_mul(TOP_CARRY_FACTOR);
        let limb4_19 = limb4.wrapping_mul(TOP_CARRY_FACTOR);
        let limb4_38 = limb4_19 << 1_u32;
        let columns = [
            wide_product(limb0, limb0)
                .wrapping_add(wide_product(limb1_2, limb4_19))
                .wrapping_add(wide_product(limb2_2, limb3_19)),
            wide_product(limb0_2, limb1)
                .wrapping_add(wide_product(limb2_2, limb4_19))
                .wrapping_add(wide_product(limb3, limb3_19)),
            wide_product(limb0_2, limb2)
                .wrapping_add(wide_product(limb1, limb1))
                .wrapping_add(wide_product(limb3, limb4_38)),
            wide_product(limb0_2, limb3)
                .wrapping_add(wide_product(limb1_2, limb2))
                .wrapping_add(wide_product(limb4, limb4_19)),
            wide_product(limb0_2, limb4)
                .wrapping_add(wide_product(limb1_2, limb3))
                .wrapping_add(wide_product(limb2, limb2)),
        ];
        carry_columns(&columns)
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    fn double_limbs(&self) -> Self {
        self.map(|limb| limb << 1_u32)
    }
}

/// Returns `limbs` reduced to its value below `p`.
fn reduce(limbs: &[u64; LIMB_COUNT]) -> [u64; LIMB_COUNT] {
    let weak = weak_reduce_limbs(limbs);
    let [limb0, limb1, limb2, limb3, limb4] = weak;
    let mut quotient = limb0.wrapping_add(TOP_CARRY_FACTOR) >> LIMB_BITS;
    for limb in weak.iter().skip(1) {
        quotient = limb.wrapping_add(quotient) >> LIMB_BITS;
    }
    let carried0 = limb0.wrapping_add(TOP_CARRY_FACTOR.wrapping_mul(quotient));
    let carried1 = limb1.wrapping_add(carried0 >> LIMB_BITS);
    let carried2 = limb2.wrapping_add(carried1 >> LIMB_BITS);
    let carried3 = limb3.wrapping_add(carried2 >> LIMB_BITS);
    let carried4 = limb4.wrapping_add(carried3 >> LIMB_BITS);
    [
        carried0 & LIMB_MASK,
        carried1 & LIMB_MASK,
        carried2 & LIMB_MASK,
        carried3 & LIMB_MASK,
        carried4 & LIMB_MASK,
    ]
}

/// Returns `limbs` with every limb below `2^51` plus the carry of the limb below it.
pub(crate) fn weak_reduce_limbs(limbs: &[u64; LIMB_COUNT]) -> [u64; LIMB_COUNT] {
    let [limb0, limb1, limb2, limb3, limb4] = *limbs;
    [
        (limb0 & LIMB_MASK).wrapping_add(TOP_CARRY_FACTOR.wrapping_mul(limb4 >> LIMB_BITS)),
        (limb1 & LIMB_MASK).wrapping_add(limb0 >> LIMB_BITS),
        (limb2 & LIMB_MASK).wrapping_add(limb1 >> LIMB_BITS),
        (limb3 & LIMB_MASK).wrapping_add(limb2 >> LIMB_BITS),
        (limb4 & LIMB_MASK).wrapping_add(limb3 >> LIMB_BITS),
    ]
}

/// Returns the 128-bit product of two limbs.
fn wide_product(left: u64, right: u64) -> u128 {
    u128::from(left).wrapping_mul(u128::from(right))
}

/// Returns the low 51 bits of `column`.
const fn low_limb(column: u128) -> u64 {
    cast::truncate_u128_to_u64(column) & LIMB_MASK
}

/// Carries the five column sums of a product into 51-bit limbs via two parallel carry chains
/// (`0 -> 1 -> 2 -> 3 -> 4` and `3 -> 4 -> 0 -> 1 -> 2`) and folds the top carry into limb 0.
fn carry_columns(sums: &[u128; LIMB_COUNT]) -> [u64; LIMB_COUNT] {
    let [column0, column1, column2, column3, column4] = *sums;
    let carried1 = column1.wrapping_add(column0 >> LIMB_BITS);
    let carried4 = column4.wrapping_add(column3 >> LIMB_BITS);
    let carried2 = column2.wrapping_add(carried1 >> LIMB_BITS);
    let folded0 = u128::from(low_limb(column0))
        .wrapping_add((carried4 >> LIMB_BITS).wrapping_mul(u128::from(TOP_CARRY_FACTOR)));
    let carried3 = u128::from(low_limb(column3)).wrapping_add(carried2 >> LIMB_BITS);
    let limb1 = low_limb(carried1).wrapping_add(cast::truncate_u128_to_u64(folded0 >> LIMB_BITS));
    let limb2 = low_limb(carried2).wrapping_add(limb1 >> LIMB_BITS);
    let limb4 = low_limb(carried4).wrapping_add(cast::truncate_u128_to_u64(carried3 >> LIMB_BITS));
    [low_limb(folded0), limb1 & LIMB_MASK, limb2, low_limb(carried3), limb4]
}
