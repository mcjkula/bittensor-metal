//! 12-limb `u32` CIOS Montgomery multiplication and reduction using `u32::carrying_mul_add`,
//! compiling to single-cycle Cortex-M33 `UMAAL` instructions.

use crate::bls12_381::field::{self, montgomery, product};
use crate::cast;

/// 32-bit limbs of an element of Fp.
const LIMBS_32: usize = field::FP_LIMBS * 2;

/// 32-bit limbs of a double-width product.
const WIDE_32: usize = product::WIDE_LIMBS * 2;

/// The BLS12-381 prime `p` as 12 little-endian `u32` limbs.
const FP_MODULUS_32: [u32; LIMBS_32] = unpack_6(montgomery::FP_MODULUS.limbs());

/// `-p[0]^-1 mod 2^32`.
const FP_INVERSE_32: u32 = cast::truncate_u64_to_u32(montgomery::FP_MODULUS.inverse());

const _: () = assert!(
    FP_INVERSE_32.wrapping_mul(FP_MODULUS_32[0]) == u32::MAX,
    "32-bit Montgomery inverse matches lowest 32-bit limb of p"
);

/// Splits six `u64` limbs into twelve little-endian `u32` limbs.
const fn unpack_6(limbs: &[u64; field::FP_LIMBS]) -> [u32; LIMBS_32] {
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
fn pack_6(limbs: &[u32; LIMBS_32]) -> [u64; field::FP_LIMBS] {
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

/// Returns `left * right / R` modulo p via 12-limb `u32` CIOS (`UMAAL`).
// reason: one compact out-of-line CIOS body serves both `mul` and `square` on Cortex-M33,
// saving 5-6.8 KB of flash over unrolled 64-bit software squaring.
#[inline(never)]
pub(crate) fn mul(
    left: &[u64; field::FP_LIMBS],
    right: &[u64; field::FP_LIMBS],
) -> [u64; field::FP_LIMBS] {
    let left_32 = unpack_6(left);
    let right_32 = unpack_6(right);
    let mut limbs = [0_u32; LIMBS_32];
    for right_word in right_32 {
        let mut carry1: u32 = 0;
        let mut carry2: u32 = 0;
        let mut factor: u32 = 0;
        let mut previous: Option<&mut u32> = None;
        // reason: all three arrays hold `LIMBS_32` limbs by their types.
        for ((slot, left_word), modulus_word) in limbs.iter_mut().zip(left_32).zip(FP_MODULUS_32) {
            let (sum, c1) = left_word.carrying_mul_add(right_word, *slot, carry1);
            carry1 = c1;
            match previous {
                None => {
                    // reason: the Montgomery reduction factor intentionally wraps modulo 2^32.
                    factor = sum.wrapping_mul(FP_INVERSE_32);
                    let (_, c2) = factor.carrying_mul_add(modulus_word, sum, 0);
                    carry2 = c2;
                }
                Some(lower) => {
                    let (reduced, c2) = factor.carrying_mul_add(modulus_word, sum, carry2);
                    carry2 = c2;
                    *lower = reduced;
                }
            }
            previous = Some(slot);
        }
        if let Some(top) = previous {
            // reason: top limb of `p` is `< 2^29`, so `carry1 + carry2 < 2^30 < 2^32`.
            *top = carry1.wrapping_add(carry2);
        }
    }
    montgomery::conditional_subtract(&pack_6(&limbs), &montgomery::FP_MODULUS)
}

/// Returns the unreduced 12-limb `u64` product via 12x12 `u32::carrying_mul_add` (`UMAAL`).
// reason: one compact out-of-line schoolbook loop for 32-bit targets.
#[inline(never)]
pub(crate) fn mul_unreduced(
    left: &[u64; field::FP_LIMBS],
    right: &[u64; field::FP_LIMBS],
) -> [u64; product::WIDE_LIMBS] {
    let left_32 = unpack_6(left);
    let right_32 = unpack_6(right);
    let mut wide = [0_u32; WIDE_32];
    for (offset, right_word) in right_32.into_iter().enumerate() {
        let mut carry: u32 = 0;
        // reason: `offset < 12`, so `offset + 13 <= 24 = WIDE_32`.
        if let Some(window) = wide.get_mut(offset..offset.wrapping_add(LIMBS_32 + 1))
            && let Some((top, body)) = window.split_last_mut()
        {
            // reason: `body` has length `LIMBS_32`, matching `left_32`.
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
    for step in 0..LIMBS_32 {
        if let Some(tail) = wide.get_mut(step..)
            && let Some(([low, window @ ..], above)) = tail.split_first_chunk_mut::<LIMBS_32>()
        {
            // reason: the Montgomery reduction factor intentionally wraps modulo 2^32.
            let factor = low.wrapping_mul(FP_INVERSE_32);
            let [m0, moduli @ ..] = FP_MODULUS_32;
            let (_, mut carry) = factor.carrying_mul_add(m0, *low, 0);
            // reason: `window` and `moduli` both have length `LIMBS_32 - 1`.
            for (slot, modulus_word) in window.iter_mut().zip(moduli) {
                let (sum, next_carry) = factor.carrying_mul_add(modulus_word, *slot, carry);
                *slot = sum;
                carry = next_carry;
            }
            let mut overflow = carry;
            for slot in above {
                let (sum, carry_out) = slot.overflowing_add(overflow);
                *slot = sum;
                overflow = u32::from(carry_out);
            }
        }
    }
    let top = wide.last_chunk::<LIMBS_32>().copied().unwrap_or([0_u32; LIMBS_32]);
    montgomery::conditional_subtract(&pack_6(&top), &montgomery::FP_MODULUS)
}
