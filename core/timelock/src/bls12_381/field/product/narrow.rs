//! 12-limb `u32` CIOS Montgomery multiplication and reduction using `u32::carrying_mul_add`,
//! compiling to single-cycle Cortex-M33 `UMAAL` instructions.

use crate::bls12_381::field::{self, montgomery, product};
use crate::cast;

/// 32-bit limbs of a double-width product.
const WIDE_32: usize = product::WIDE_LIMBS * 2;

/// Returns `left * right / R` modulo p via 12-limb `u32` CIOS (`UMAAL`).
// reason: one compact out-of-line CIOS body serves both `mul` and `square` on Cortex-M33,
// saving 5-6.8 KB of flash over unrolled 64-bit software squaring.
#[inline(never)]
pub(crate) fn mul(
    left: &[u64; field::FP_LIMBS],
    right: &[u64; field::FP_LIMBS],
) -> [u64; field::FP_LIMBS] {
    let left_32 = montgomery::unpack_fp(left);
    let right_32 = montgomery::unpack_fp(right);
    let [first_left, rest_left @ ..] = left_32;
    let [first_mod, rest_mod @ ..] = montgomery::FP_MODULUS_32;
    let mut limbs = [0_u32; montgomery::FP_LIMBS_32];
    for right_word in right_32 {
        let [first_slot, rest_slots @ ..] = &mut limbs;
        let (first_sum, mut carry1) = first_left.carrying_mul_add(right_word, *first_slot, 0);
        // reason: the Montgomery reduction factor intentionally wraps modulo 2^32.
        let factor = first_sum.wrapping_mul(montgomery::FP_INVERSE_32);
        let (_, mut carry2) = factor.carrying_mul_add(first_mod, first_sum, 0);
        let mut lower = first_slot;
        // reason: all three tails hold `FP_LIMBS_32 - 1` limbs.
        for ((slot, left_word), modulus_word) in rest_slots.iter_mut().zip(rest_left).zip(rest_mod)
        {
            let (sum, c1) = left_word.carrying_mul_add(right_word, *slot, carry1);
            carry1 = c1;
            let (reduced, c2) = factor.carrying_mul_add(modulus_word, sum, carry2);
            carry2 = c2;
            *lower = reduced;
            lower = slot;
        }
        // reason: top limb of `p` is `< 2^29`, so `carry1 + carry2 < 2^30 < 2^32`.
        *lower = carry1.wrapping_add(carry2);
    }
    montgomery::conditional_subtract(&montgomery::pack_fp(&limbs), &montgomery::FP_MODULUS)
}

/// Returns the unreduced 12-limb `u64` product via 12x12 `u32::carrying_mul_add` (`UMAAL`).
// reason: one compact out-of-line schoolbook loop for 32-bit targets.
#[inline(never)]
pub(crate) fn mul_unreduced(
    left: &[u64; field::FP_LIMBS],
    right: &[u64; field::FP_LIMBS],
) -> [u64; product::WIDE_LIMBS] {
    let left_32 = montgomery::unpack_fp(left);
    let right_32 = montgomery::unpack_fp(right);
    let mut wide = [0_u32; WIDE_32];
    for (offset, right_word) in right_32.into_iter().enumerate() {
        let mut carry: u32 = 0;
        // reason: `offset < 12`, so `offset + 13 <= 24 = WIDE_32`.
        if let Some(window) = wide.get_mut(offset..offset.wrapping_add(montgomery::FP_LIMBS_32 + 1))
            && let Some((top, body)) = window.split_last_mut()
        {
            // reason: `body` has length `FP_LIMBS_32`, matching `left_32`.
            for (slot, left_word) in body.iter_mut().zip(left_32) {
                let (sum, next_carry) = left_word.carrying_mul_add(right_word, *slot, carry);
                *slot = sum;
                carry = next_carry;
            }
            *top = carry;
        }
    }
    let mut output = [0_u64; product::WIDE_LIMBS];
    let (pairs, _) = wide.as_chunks::<2>();
    // reason: `WIDE_32 = 2 * WIDE_LIMBS` pairs match `WIDE_LIMBS` output words.
    for (slot, &[lo, hi]) in output.iter_mut().zip(pairs) {
        *slot = u64::from(lo) | (u64::from(hi) << u32::BITS);
    }
    output
}

/// Reduces a 12-limb `u64` value (`< p * 2^384`) modulo `p` via 12 `u32` Montgomery steps.
// reason: one compact out-of-line reduction loop for 32-bit targets.
#[inline(never)]
pub(crate) fn reduce_wide(wide_64: &[u64; product::WIDE_LIMBS]) -> [u64; field::FP_LIMBS] {
    let mut wide = [0_u32; WIDE_32];
    let (pairs, _) = wide.as_chunks_mut::<2>();
    // reason: `WIDE_32 = 2 * WIDE_LIMBS` pairs match `WIDE_LIMBS` input words.
    for (pair, &word) in pairs.iter_mut().zip(wide_64.iter()) {
        *pair = [cast::truncate_u64_to_u32(word), cast::truncate_u64_to_u32(word >> u32::BITS)];
    }
    let [m0, moduli @ ..] = montgomery::FP_MODULUS_32;
    let mut carry2 = false;
    for step in 0..montgomery::FP_LIMBS_32 {
        if let Some(tail) = wide.get_mut(step..)
            && let Some(([low, window @ ..], [top_slot, ..])) =
                tail.split_first_chunk_mut::<{ montgomery::FP_LIMBS_32 }>()
        {
            // reason: the Montgomery reduction factor intentionally wraps modulo 2^32.
            let factor = low.wrapping_mul(montgomery::FP_INVERSE_32);
            let (_, mut carry) = factor.carrying_mul_add(m0, *low, 0);
            // reason: `window` and `moduli` both have length `FP_LIMBS_32 - 1`.
            for (slot, modulus_word) in window.iter_mut().zip(moduli) {
                let (sum, next_carry) = factor.carrying_mul_add(modulus_word, *slot, carry);
                *slot = sum;
                carry = next_carry;
            }
            (*top_slot, carry2) = top_slot.carrying_add(carry, carry2);
        }
    }
    let top = wide
        .last_chunk::<{ montgomery::FP_LIMBS_32 }>()
        .copied()
        .unwrap_or([0_u32; montgomery::FP_LIMBS_32]);
    montgomery::conditional_subtract(&montgomery::pack_fp(&top), &montgomery::FP_MODULUS)
}
