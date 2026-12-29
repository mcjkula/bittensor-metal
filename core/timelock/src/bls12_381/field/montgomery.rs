//! Montgomery arithmetic on little-endian arrays of 64-bit limbs, shared by
//! the base field and the scalar field.

use core::cmp::Ordering;

use bittensor_timing::Choice;
use zeroize::Zeroize;

use crate::bls12_381::field;
use crate::{cast, wipe};

/// Newton steps that lift the inverse of an odd word from 1 bit to 64.
const NEWTON_STEPS: u32 = 6;

/// The 2 of the Newton step x (2 - a x) toward the inverse of a modulo 2^64.
const NEWTON_TWO: u64 = 2;

/// The parameters of Fp.
pub(crate) const FP_MODULUS: Modulus<{ field::FP_LIMBS }> = Modulus {
    limbs: [
        0xB9FE_FFFF_FFFF_AAAB,
        0x1EAB_FFFE_B153_FFFF,
        0x6730_D2A0_F6B0_F624,
        0x6477_4B84_F385_12BF,
        0x4B1B_A7B6_434B_ACD7,
        0x1A01_11EA_397F_E69A,
    ],
    inverse: negated_inverse(0xB9FE_FFFF_FFFF_AAAB),
    one: [
        0x7609_0000_0002_FFFD,
        0xEBF4_000B_C40C_0002,
        0x5F48_9857_53C7_58BA,
        0x77CE_5853_7052_5745,
        0x5C07_1A97_A256_EC6D,
        0x15F6_5EC3_FA80_E493,
    ],
    r2: [
        0xF4DF_1F34_1C34_1746,
        0x0A76_E6A6_09D1_04F1,
        0x8DE5_476C_4C95_B6D5,
        0x67EB_88A9_939D_83C0,
        0x9A79_3E85_B519_952D,
        0x1198_8FE5_92CA_E3AA,
    ],
    r3: [
        0xED48_AC6B_D94C_A1E0,
        0x315F_831E_03A7_ADF8,
        0x9A53_352A_615E_29DD,
        0x34C0_4E5E_921E_1761,
        0x2512_D435_6572_4728,
        0x0AA6_3460_9175_5D4D,
    ],
    canonical_reductions: 9,
    high_reductions: 0,
};

/// 32-bit limbs of an element of Fp.
pub(crate) const FP_LIMBS_32: usize = field::FP_LIMBS * 2;

/// The BLS12-381 prime `p` as 12 little-endian `u32` limbs.
pub(crate) const FP_MODULUS_32: [u32; FP_LIMBS_32] = unpack_fp(FP_MODULUS.limbs());

/// `-p[0]^-1 mod 2^32`.
pub(crate) const FP_INVERSE_32: u32 = cast::truncate_u64_to_u32(FP_MODULUS.inverse());

const _: () = assert!(
    FP_INVERSE_32.wrapping_mul(FP_MODULUS_32[0]) == u32::MAX,
    "32-bit Montgomery inverse matches lowest 32-bit limb of p"
);

/// The parameters of Fr.
pub(crate) const FR_MODULUS: Modulus<{ field::FR_LIMBS }> = Modulus {
    limbs: [
        0xFFFF_FFFF_0000_0001,
        0x53BD_A402_FFFE_5BFE,
        0x3339_D808_09A1_D805,
        0x73ED_A753_299D_7D48,
    ],
    inverse: negated_inverse(0xFFFF_FFFF_0000_0001),
    one: [
        0x0000_0001_FFFF_FFFE,
        0x5884_B7FA_0003_4802,
        0x998C_4FEF_ECBC_4FF5,
        0x1824_B159_ACC5_056F,
    ],
    r2: [
        0xC999_E990_F3F2_9C6D,
        0x2B6C_EDCB_8792_5C23,
        0x05D3_1496_7254_398F,
        0x0748_D9D9_9F59_FF11,
    ],
    r3: [
        0xC62C_1807_439B_73AF,
        0x1B3E_0D18_8CF0_6990,
        0x73D1_3C71_C7B5_F418,
        0x6E2A_5BB9_C8DB_33E9,
    ],
    canonical_reductions: 2,
    high_reductions: 2,
};

/// The parameters of one prime field of `N` limbs.
#[derive(Debug)]
pub(crate) struct Modulus<const N: usize> {
    /// The prime, little-endian.
    limbs: [u64; N],
    /// The negated inverse of the lowest limb modulo 2^64.
    inverse: u64,
    /// The Montgomery radix R = 2^(64 N) modulo the prime: one in Montgomery form.
    one: [u64; N],
    /// R^2 modulo the prime: multiplying by it enters Montgomery form.
    r2: [u64; N],
    /// R^3 modulo the prime: multiplying by it enters Montgomery form from a value that is R
    /// times too small.
    r3: [u64; N],
    /// How many subtractions of the prime reduce any value of `N` limbs.
    canonical_reductions: usize,
    /// How many subtractions of the prime reduce any value of the limbs above `N` that an input
    /// of 64 bytes reaches.
    high_reductions: usize,
}

/// A limb array that the out-of-line wipe clears.
#[derive(Debug)]
pub(crate) struct Limbs<const N: usize>([u64; N]);

impl<const N: usize> Modulus<N> {
    /// The prime, little-endian.
    pub(crate) const fn limbs(&self) -> &[u64; N] {
        &self.limbs
    }

    /// The negated inverse of the lowest limb modulo 2^64.
    pub(crate) const fn inverse(&self) -> u64 {
        self.inverse
    }

    /// One in Montgomery form.
    pub(crate) const fn one(&self) -> &[u64; N] {
        &self.one
    }

    /// R^2 modulo the prime.
    pub(crate) const fn r2(&self) -> &[u64; N] {
        &self.r2
    }

    /// R^3 modulo the prime.
    pub(crate) const fn r3(&self) -> &[u64; N] {
        &self.r3
    }

    /// How many subtractions of the prime reduce any value of `N` limbs.
    pub(crate) const fn canonical_reductions(&self) -> usize {
        self.canonical_reductions
    }

    /// How many subtractions of the prime reduce the high limbs of a 64-byte input.
    pub(crate) const fn high_reductions(&self) -> usize {
        self.high_reductions
    }
}

impl<const N: usize> Limbs<N> {
    /// Holds `words`.
    pub(crate) const fn new(words: [u64; N]) -> Self {
        Self(words)
    }

    /// The words.
    pub(crate) const fn words(&self) -> &[u64; N] {
        &self.0
    }

    /// The words as mutable.
    pub(crate) const fn words_mut(&mut self) -> &mut [u64; N] {
        &mut self.0
    }
}

impl<const N: usize> Zeroize for Limbs<N> {
    // laws: unverified -- wipes limb array through foreign zeroize crate
    fn zeroize(&mut self) {
        wipe::words(&mut self.0);
    }
}

/// Returns the negated inverse of `value` modulo 2^64, for an odd `value`, by Newton steps.
pub(crate) const fn negated_inverse(value: u64) -> u64 {
    let mut result: u64 = 1;
    let mut step: u32 = 0;
    // Bound: runs exactly `NEWTON_STEPS` iterations, incrementing `step` each pass.
    while step < NEWTON_STEPS {
        result = result.wrapping_mul(NEWTON_TWO.wrapping_sub(value.wrapping_mul(result)));
        step = step.wrapping_add(1);
    }
    0_u64.wrapping_sub(result)
}

/// Returns the low limb of `left * right + addend + carry` and leaves its high limb in `carry`.
pub(crate) fn multiply_accumulate(addend: u64, left: u64, right: u64, carry: &mut u64) -> u64 {
    let sum = u128::from(left)
        .wrapping_mul(u128::from(right))
        .wrapping_add(u128::from(addend))
        .wrapping_add(u128::from(*carry));
    *carry = high_word(sum);
    low_word(sum)
}

/// Returns `left * right / R` modulo the prime, reduced.
pub(crate) fn mul<const N: usize>(
    left: &[u64; N],
    right: &[u64; N],
    modulus: &Modulus<N>,
) -> [u64; N] {
    let mut result = [0_u64; N];
    let (Some((first_left, rest_left)), Some((first_mod, rest_mod))) =
        (left.split_first(), modulus.limbs().split_first())
    else {
        return result;
    };
    for &right_word in right {
        let Some((first_slot, rest_slots)) = result.split_first_mut() else { return result };
        let mut carry1: u64 = 0;
        let mut carry2: u64 = 0;
        let first_row = multiply_accumulate(*first_slot, *first_left, right_word, &mut carry1);
        // reason: the Montgomery reduction factor intentionally wraps modulo 2^64.
        let factor = first_row.wrapping_mul(modulus.inverse());
        let _: u64 = multiply_accumulate(first_row, factor, *first_mod, &mut carry2);
        let mut lower = first_slot;
        // reason: all three tails hold `N - 1` limbs.
        for ((slot, &left_word), &modulus_word) in
            rest_slots.iter_mut().zip(rest_left).zip(rest_mod)
        {
            let row = multiply_accumulate(*slot, left_word, right_word, &mut carry1);
            *lower = multiply_accumulate(row, factor, modulus_word, &mut carry2);
            lower = slot;
        }
        // reason: top limb of BLS12-381 moduli is `< 2^63`, so `carry1 + carry2 < 2^64`.
        *lower = carry1.wrapping_add(carry2);
    }
    conditional_subtract(&result, modulus)
}

/// Returns `left + right` without reducing, for reduced Fp operands (`left + right < 2p < 2^382`).
#[cfg(target_pointer_width = "64")]
pub(crate) fn add_unreduced_fp(
    left: &[u64; field::FP_LIMBS],
    right: &[u64; field::FP_LIMBS],
) -> [u64; field::FP_LIMBS] {
    let mut result = [0_u64; field::FP_LIMBS];
    let mut carry = false;
    // reason: all three arrays hold `FP_LIMBS` limbs by their types.
    for ((slot, &left_word), &right_word) in result.iter_mut().zip(left).zip(right) {
        (*slot, carry) = left_word.carrying_add(right_word, carry);
    }
    result
}

/// Returns `left + right` without reducing, for reduced Fp operands (`left + right < 2p < 2^382`).
#[cfg(not(target_pointer_width = "64"))]
pub(crate) fn add_unreduced_fp(
    left: &[u64; field::FP_LIMBS],
    right: &[u64; field::FP_LIMBS],
) -> [u64; field::FP_LIMBS] {
    let mut result = [0_u64; field::FP_LIMBS];
    let mut carry: u64 = 0;
    // reason: all three arrays hold `FP_LIMBS` limbs by their types.
    for ((slot, &left_word), &right_word) in result.iter_mut().zip(left).zip(right) {
        *slot = add_with_carry(left_word, right_word, &mut carry);
    }
    result
}

/// Returns `value / 2` modulo `p` for a reduced Fp operand, in constant time: adds `p` iff odd,
/// then shifts right by 1 bit.
pub(crate) fn div2_fp(value: &[u64; field::FP_LIMBS]) -> [u64; field::FP_LIMBS] {
    let odd = Choice::from_low_bit(low_byte(value[0] & 1));
    let addend = bittensor_timing::select(*FP_MODULUS.limbs(), [0; field::FP_LIMBS], odd);
    let mut sum = add_unreduced_fp(value, &addend);
    let [s0, s1, s2, s3, s4, s5] = sum;
    sum = [
        (s0 >> 1_u32) | (s1 << 63_u32),
        (s1 >> 1_u32) | (s2 << 63_u32),
        (s2 >> 1_u32) | (s3 << 63_u32),
        (s3 >> 1_u32) | (s4 << 63_u32),
        (s4 >> 1_u32) | (s5 << 63_u32),
        s5 >> 1_u32,
    ];
    sum
}

/// Returns `left + right` modulo the prime, for reduced operands.
#[cfg(target_pointer_width = "64")]
pub(crate) fn add<const N: usize>(
    left: &[u64; N],
    right: &[u64; N],
    modulus: &Modulus<N>,
) -> [u64; N] {
    let mut result = [0_u64; N];
    let mut carry = false;
    // reason: the three arrays hold `N` limbs by their types.
    for ((slot, &left_word), &right_word) in result.iter_mut().zip(left).zip(right) {
        (*slot, carry) = left_word.carrying_add(right_word, carry);
    }
    conditional_subtract(&result, modulus)
}

/// Returns `left + right` modulo the prime, for reduced operands.
#[cfg(not(target_pointer_width = "64"))]
pub(crate) fn add<const N: usize>(
    left: &[u64; N],
    right: &[u64; N],
    modulus: &Modulus<N>,
) -> [u64; N] {
    let mut result = [0_u64; N];
    let mut carry: u64 = 0;
    // reason: the three arrays hold `N` limbs by their types.
    for ((slot, &left_word), &right_word) in result.iter_mut().zip(left).zip(right) {
        *slot = add_with_carry(left_word, right_word, &mut carry);
    }
    conditional_subtract(&result, modulus)
}

/// Returns `left - right` modulo the prime, for reduced operands.
#[cfg(target_pointer_width = "64")]
pub(crate) fn sub<const N: usize>(
    left: &[u64; N],
    right: &[u64; N],
    modulus: &Modulus<N>,
) -> [u64; N] {
    let mut result = [0_u64; N];
    let mut borrow = false;
    // reason: the three arrays hold `N` limbs by their types.
    for ((slot, &left_word), &right_word) in result.iter_mut().zip(left).zip(right) {
        (*slot, borrow) = left_word.borrowing_sub(right_word, borrow);
    }
    let addends =
        bittensor_timing::select(*modulus.limbs(), [0; N], Choice::from_low_bit(u8::from(borrow)));
    let mut carry = false;
    // reason: both arrays hold `N` limbs by their types.
    for (slot, &addend) in result.iter_mut().zip(&addends) {
        (*slot, carry) = slot.carrying_add(addend, carry);
    }
    result
}

/// Returns `left - right` modulo the prime, for reduced operands.
#[cfg(not(target_pointer_width = "64"))]
pub(crate) fn sub<const N: usize>(
    left: &[u64; N],
    right: &[u64; N],
    modulus: &Modulus<N>,
) -> [u64; N] {
    let mut result = [0_u64; N];
    let mut carry: u64 = 1;
    // reason: the three arrays hold `N` limbs by their types.
    for ((slot, &left_word), &right_word) in result.iter_mut().zip(left).zip(right) {
        *slot = add_with_carry(left_word, !right_word, &mut carry);
    }
    let borrow = Choice::from_low_bit(low_byte(carry ^ 1));
    let addends = bittensor_timing::select(*modulus.limbs(), [0; N], borrow);
    carry = 0;
    // reason: both arrays hold `N` limbs by their types.
    for (slot, &addend) in result.iter_mut().zip(&addends) {
        *slot = add_with_carry(*slot, addend, &mut carry);
    }
    result
}

/// Returns `value` less the prime when it is at least the prime, and `value` otherwise, with no
/// branch on `value`.
#[cfg(target_pointer_width = "64")]
pub(crate) fn conditional_subtract<const N: usize>(
    value: &[u64; N],
    modulus: &Modulus<N>,
) -> [u64; N] {
    let mut difference = [0_u64; N];
    let mut borrow = false;
    // reason: the three arrays hold `N` limbs by their types.
    for ((slot, &value_word), &modulus_word) in
        difference.iter_mut().zip(value).zip(modulus.limbs())
    {
        (*slot, borrow) = value_word.borrowing_sub(modulus_word, borrow);
    }
    bittensor_timing::select(difference, *value, Choice::from_low_bit(u8::from(!borrow)))
}

/// Returns `value` less the prime when it is at least the prime, and `value` otherwise, with no
/// branch on `value`.
#[cfg(not(target_pointer_width = "64"))]
pub(crate) fn conditional_subtract<const N: usize>(
    value: &[u64; N],
    modulus: &Modulus<N>,
) -> [u64; N] {
    let mut difference = [0_u64; N];
    let mut carry: u64 = 1;
    // reason: the three arrays hold `N` limbs by their types.
    for ((slot, &value_word), &modulus_word) in
        difference.iter_mut().zip(value).zip(modulus.limbs())
    {
        *slot = add_with_carry(value_word, !modulus_word, &mut carry);
    }
    bittensor_timing::select(difference, *value, Choice::from_low_bit(low_byte(carry)))
}

/// Returns the low limb of `left + right + carry` and leaves its carry in `carry`, for a carry of
/// 0 or 1: 32-bit half-splitting avoids flag spilling on Cortex-M33.
#[cfg(not(target_pointer_width = "64"))]
pub(crate) fn add_with_carry(left: u64, right: u64, carry: &mut u64) -> u64 {
    let low = u64::from(cast::truncate_u64_to_u32(left))
        .wrapping_add(u64::from(cast::truncate_u64_to_u32(right)))
        .wrapping_add(*carry);
    let high = (left >> u32::BITS).wrapping_add(right >> u32::BITS).wrapping_add(low >> u32::BITS);
    *carry = high >> u32::BITS;
    (high << u32::BITS) | u64::from(cast::truncate_u64_to_u32(low))
}

/// Returns the order of two canonical values, after reading every limb of both.
pub(crate) fn compare<const N: usize>(left: &[u64; N], right: &[u64; N]) -> Ordering {
    let mut greater: u8 = 0;
    let mut less: u8 = 0;
    // reason: both arrays hold `N` limbs by their types.
    for (left_word, right_word) in left.iter().zip(right).rev() {
        let undecided = (greater | less) ^ 1;
        less |= undecided & u8::from(left_word < right_word);
        greater |= undecided & u8::from(right_word < left_word);
    }
    if greater != 0 {
        Ordering::Greater
    } else if less != 0 {
        Ordering::Less
    } else {
        Ordering::Equal
    }
}

/// Returns 1 when every limb of `value` is zero and 0 otherwise, without a branch.
pub(crate) fn zero_flag<const N: usize>(value: &[u64; N]) -> u64 {
    let mut aggregate: u64 = 0;
    for &word in value {
        aggregate |= word;
    }
    // reason: bit 63 of `x | -x` is 1 iff `x != 0`, without a branch.
    ((aggregate | aggregate.wrapping_neg()) >> 63_u32) ^ 1
}

/// Returns 1 when the limbs of `left` and `right` are equal and 0 otherwise, without a branch.
pub(crate) fn equal_flag<const N: usize>(left: &[u64; N], right: &[u64; N]) -> u64 {
    let mut difference: u64 = 0;
    // reason: both arrays hold `N` limbs by their types.
    for (left_word, right_word) in left.iter().zip(right) {
        difference |= left_word ^ right_word;
    }
    // reason: bit 63 of `x | -x` is 1 iff `x != 0`, without a branch.
    ((difference | difference.wrapping_neg()) >> 63_u32) ^ 1
}

/// Returns `u64::MAX` when the low bit of `on` is 1 and `0` when it is 0, behind one timing
/// barrier.
pub(crate) fn select_mask(on: u64) -> u64 {
    // reason: two's-complement negation turns 0 or 1 into an all-zeros or all-ones mask.
    u64::from(bittensor_timing::opaque(low_byte(on) & 1)).wrapping_neg()
}

/// Splits six `u64` limbs into twelve little-endian `u32` limbs.
pub(crate) const fn unpack_fp(limbs: &[u64; field::FP_LIMBS]) -> [u32; FP_LIMBS_32] {
    let [w0, w1, w2, w3, w4, w5] = *limbs;
    [
        cast::truncate_u64_to_u32(w0),
        cast::truncate_u64_to_u32(w0 >> u32::BITS),
        cast::truncate_u64_to_u32(w1),
        cast::truncate_u64_to_u32(w1 >> u32::BITS),
        cast::truncate_u64_to_u32(w2),
        cast::truncate_u64_to_u32(w2 >> u32::BITS),
        cast::truncate_u64_to_u32(w3),
        cast::truncate_u64_to_u32(w3 >> u32::BITS),
        cast::truncate_u64_to_u32(w4),
        cast::truncate_u64_to_u32(w4 >> u32::BITS),
        cast::truncate_u64_to_u32(w5),
        cast::truncate_u64_to_u32(w5 >> u32::BITS),
    ]
}

/// Joins twelve little-endian `u32` limbs into six `u64` limbs.
pub(crate) fn pack_fp(limbs: &[u32; FP_LIMBS_32]) -> [u64; field::FP_LIMBS] {
    let [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11] = *limbs;
    [
        u64::from(a0) | (u64::from(a1) << u32::BITS),
        u64::from(a2) | (u64::from(a3) << u32::BITS),
        u64::from(a4) | (u64::from(a5) << u32::BITS),
        u64::from(a6) | (u64::from(a7) << u32::BITS),
        u64::from(a8) | (u64::from(a9) << u32::BITS),
        u64::from(a10) | (u64::from(a11) << u32::BITS),
    ]
}

/// The high 64 bits of `value`.
pub(crate) const fn high_word(value: u128) -> u64 {
    low_word(value >> u64::BITS)
}

/// The low 64 bits of `value`.
pub(crate) const fn low_word(value: u128) -> u64 {
    cast::truncate_u128_to_u64(value)
}

/// The low 8 bits of `value`.
pub(crate) const fn low_byte(value: u64) -> u8 {
    cast::truncate_u64_to_u8(value)
}

#[cfg(test)]
pub(crate) mod tests {
    //! The Montgomery parameters of both fields recomputed as integers, and the integers that the
    //! tests of the other modules of BLS12-381 recompute their constants with.

    use super::*;
    use crate::bls12_381::jacobian::Coordinate;

    /// Limbs of an integer of the tests: enough for 2^1152 and for the square of p.
    pub(crate) const BIG_LIMBS: usize = 20;

    /// Bits of an integer of the tests.
    pub(crate) const BIG_BITS: usize = 1280;

    /// Bits of a limb.
    const LIMB_BITS: usize = 64;

    /// An unsigned integer of the tests, as little-endian limbs.
    pub(crate) type Big = [u64; BIG_LIMBS];

    /// Returns the integer of the little-endian `limbs`.
    pub(crate) fn big(limbs: &[u64]) -> Big {
        assert!(limbs.len() <= BIG_LIMBS, "the integer fits");
        let mut value = [0; BIG_LIMBS];
        // reason: `limbs` bounds the loop, and the assertion above keeps it within the integer.
        for (slot, limb) in value.iter_mut().zip(limbs) {
            *slot = *limb;
        }
        value
    }

    /// Returns the low `N` limbs of `value`, whose other limbs are zero.
    pub(crate) fn narrow<const N: usize>(value: &Big) -> [u64; N] {
        assert!(value[N..].iter().all(|&limb| limb == 0), "the integer fits {N} limbs");
        let mut limbs = [0; N];
        // reason: the `N` limbs of the result bound the loop; the limbs above them are zero.
        for (slot, limb) in limbs.iter_mut().zip(value) {
            *slot = *limb;
        }
        limbs
    }

    /// Returns `left + right`.
    pub(crate) fn add_big(left: &Big, right: &Big) -> Big {
        let mut sum = [0; BIG_LIMBS];
        let mut carry = false;
        // reason: the three arrays hold `BIG_LIMBS` limbs by their types.
        for ((limb, left_limb), right_limb) in sum.iter_mut().zip(left).zip(right) {
            (*limb, carry) = left_limb.carrying_add(*right_limb, carry);
        }
        assert!(!carry, "the sum fits");
        sum
    }

    /// Returns `left - right`, for `left` at least `right`.
    pub(crate) fn sub_big(left: &Big, right: &Big) -> Big {
        let mut difference = [0; BIG_LIMBS];
        let mut borrow = false;
        // reason: the three arrays hold `BIG_LIMBS` limbs by their types.
        for ((limb, left_limb), right_limb) in difference.iter_mut().zip(left).zip(right) {
            (*limb, borrow) = left_limb.borrowing_sub(*right_limb, borrow);
        }
        assert!(!borrow, "the difference is not negative");
        difference
    }

    /// Returns `left * right`.
    pub(crate) fn mul_big(left: &Big, right: &Big) -> Big {
        let mut product = [0; BIG_LIMBS];
        for (offset, left_limb) in left.iter().enumerate() {
            let mut carry = 0;
            // reason: the product bounds the loop; the limbs of `right` past it are checked below.
            for (limb, right_limb) in product.iter_mut().skip(offset).zip(right) {
                (*limb, carry) = left_limb.carrying_mul_add(*right_limb, *limb, carry);
            }
            let mut dropped = right.iter().skip(BIG_LIMBS.checked_sub(offset).unwrap());
            let fits = *left_limb == 0 || dropped.all(|&limb| limb == 0);
            assert!(carry == 0 && fits, "the product fits");
        }
        product
    }

    /// Returns the quotient and the remainder of `value` divided by `divisor`.
    pub(crate) fn div_small(value: &Big, divisor: u64) -> (Big, u64) {
        let mut quotient = [0; BIG_LIMBS];
        let mut remainder = 0_u64;
        let divisor = u128::from(divisor);
        // reason: both arrays hold `BIG_LIMBS` limbs by their types.
        for (limb, value_limb) in quotient.iter_mut().zip(value).rev() {
            let dividend = (u128::from(remainder) << 64_u32) | u128::from(*value_limb);
            *limb = u64::try_from(dividend.checked_div(divisor).unwrap()).unwrap();
            remainder = u64::try_from(dividend.checked_rem(divisor).unwrap()).unwrap();
        }
        (quotient, remainder)
    }

    /// Returns the limb and the shift within it of the bit `index`.
    fn position(index: usize) -> (usize, u32) {
        let limb = index.checked_div(LIMB_BITS).unwrap();
        (limb, u32::try_from(index.checked_rem(LIMB_BITS).unwrap()).unwrap())
    }

    /// Returns the bit `index` of `value`.
    pub(crate) fn bit(value: &Big, index: usize) -> u64 {
        let (limb, shift) = position(index);
        value[limb].checked_shr(shift).unwrap() & 1
    }

    /// Returns `2 value + low`, for a `low` of one bit.
    fn shifted(value: &Big, low: u64) -> Big {
        let mut result = [0; BIG_LIMBS];
        let mut carry = low;
        // reason: both arrays hold `BIG_LIMBS` limbs by their types.
        for (limb, value_limb) in result.iter_mut().zip(value) {
            (*limb, carry) = ((*value_limb << 1_u32) | carry, *value_limb >> 63_u32);
        }
        assert_eq!(carry, 0, "the doubled integer fits");
        result
    }

    /// Returns `value` modulo `modulus`, by long division one bit at a time.
    pub(crate) fn rem_big(value: &Big, modulus: &Big) -> Big {
        let mut remainder = [0; BIG_LIMBS];
        for index in (0..BIG_BITS).rev() {
            remainder = shifted(&remainder, bit(value, index));
            if compare(&remainder, modulus) != Ordering::Less {
                remainder = sub_big(&remainder, modulus);
            }
        }
        remainder
    }

    /// Returns 2^`exponent`.
    pub(crate) fn power_of_two(exponent: usize) -> Big {
        let (limb, shift) = position(exponent);
        let mut value = [0; BIG_LIMBS];
        value[limb] = 1_u64.checked_shl(shift).unwrap();
        value
    }

    /// Returns `base^exponent`, by squaring and multiplying from the top bit.
    pub(crate) fn pow<F: Coordinate>(base: &F, exponent: &Big) -> F {
        let mut power = F::ONE;
        for index in (0..BIG_BITS).rev() {
            power = power.square();
            if bit(exponent, index) == 1 {
                power = power.mul(base);
            }
        }
        power
    }

    /// Returns 2^`exponent` modulo the prime of `modulus`.
    fn power_modulo<const N: usize>(exponent: usize, modulus: &Modulus<N>) -> [u64; N] {
        narrow(&rem_big(&power_of_two(exponent), &big(modulus.limbs())))
    }

    /// Returns how many times `modulus` can be subtracted from the largest integer of `bits` bits.
    fn subtractions(bits: usize, modulus: &Big) -> usize {
        let mut value = sub_big(&power_of_two(bits), &big(&[1]));
        let mut count = 0_usize;
        while compare(&value, modulus) != Ordering::Less {
            value = sub_big(&value, modulus);
            count = count.checked_add(1).unwrap();
        }
        count
    }

    #[test]
    fn the_inverses_are_the_negated_inverses_of_the_lowest_limbs() {
        assert_eq!(FP_MODULUS.inverse().wrapping_mul(FP_MODULUS.limbs()[0]), u64::MAX);
        assert_eq!(FR_MODULUS.inverse().wrapping_mul(FR_MODULUS.limbs()[0]), u64::MAX);
    }

    #[test]
    fn the_fp_radix_powers_are_the_powers_of_two_modulo_p() {
        assert_eq!(*FP_MODULUS.one(), power_modulo(384, &FP_MODULUS));
        assert_eq!(*FP_MODULUS.r2(), power_modulo(768, &FP_MODULUS));
        assert_eq!(*FP_MODULUS.r3(), power_modulo(1152, &FP_MODULUS));
    }

    #[test]
    fn the_fr_radix_powers_are_the_powers_of_two_modulo_r() {
        assert_eq!(*FR_MODULUS.one(), power_modulo(256, &FR_MODULUS));
        assert_eq!(*FR_MODULUS.r2(), power_modulo(512, &FR_MODULUS));
        assert_eq!(*FR_MODULUS.r3(), power_modulo(768, &FR_MODULUS));
    }

    #[test]
    fn the_reduction_counts_bound_the_quotients_of_the_widest_inputs() {
        let fp = big(FP_MODULUS.limbs());
        let fr = big(FR_MODULUS.limbs());
        assert_eq!(FP_MODULUS.canonical_reductions(), subtractions(384, &fp));
        assert_eq!(FP_MODULUS.high_reductions(), subtractions(512 - 384, &fp));
        assert_eq!(FR_MODULUS.canonical_reductions(), subtractions(256, &fr));
        assert_eq!(FR_MODULUS.high_reductions(), subtractions(512 - 256, &fr));
    }

    #[test]
    fn the_carry_chain_carries_across_both_halves_of_a_limb() {
        let cases = [
            [u64::MAX, u64::MAX, 1, 0xFFFF_FFFF_FFFF_FFFF, 1],
            [u64::MAX, 0, 1, 0, 1],
            [0xFFFF_FFFF, 1, 0, 0x1_0000_0000, 0],
            [0xFFFF_FFFF, 0, 1, 0x1_0000_0000, 0],
            [0x8000_0000_0000_0000, 0x8000_0000_0000_0000, 0, 0, 1],
            [0x0123_4567_89AB_CDEF, 0xFEDC_BA98_7654_3210, 1, 0, 1],
            [0x0123_4567_89AB_CDEF, 0x1111_1111_1111_1111, 0, 0x1234_5678_9ABC_DF00, 0],
        ];
        for [left, right, carry_in, sum, carry_out] in cases {
            let (actual, overflow) = left.carrying_add(right, carry_in != 0);
            assert_eq!((actual, u64::from(overflow)), (sum, carry_out));
        }
    }

    #[test]
    fn long_division_agrees_with_u128_arithmetic() {
        let value = big(&[0x0123_4567_89AB_CDEF, 0xFEDC_BA98_7654_3210]);
        let divisor = 0x0000_0001_0000_0007;
        let expected =
            u64::try_from(0xFEDC_BA98_7654_3210_0123_4567_89AB_CDEF_u128 % u128::from(divisor))
                .unwrap();
        assert_eq!(rem_big(&value, &big(&[divisor])), big(&[expected]));
        let (quotient, remainder) = div_small(&value, divisor);
        assert_eq!(remainder, expected);
        assert_eq!(add_big(&mul_big(&quotient, &big(&[divisor])), &big(&[remainder])), value);
    }
}
