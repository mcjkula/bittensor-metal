//! 32-bit Bernstein-Yang `safegcd` (`divsteps30`, 37 batches = 1,110 steps) using
//! `u32::carrying_mul_add` (`UMAAL` on Cortex-M33).

use timing::Choice;

use crate::bls12_381::field::{self, montgomery};
use crate::cast;

/// 32-bit limbs of `Fp`.
const LIMBS_32: usize = field::FP_LIMBS * 2;

/// 32-bit limbs of an intermediate signed product (`13 * 32 = 416` bits, `> 411`).
const EXT_32: usize = LIMBS_32 + 1;

/// Entries of a 2x2 Bernstein-Yang transition matrix `[u, v, q, r]`.
const MATRIX_LEN: usize = 4;

/// Divsteps per batch on 32-bit targets.
const STEPS: u32 = 30;

/// Number of 30-step batches (`37 * 30 = 1,110 >= 1,102`).
const BATCHES: usize = 37;

/// Mask for the low 30 bits of a `u32`.
const MASK_30: u32 = (1_u32 << STEPS) - 1;

/// Complementary left-shift for a 30-bit right-shift across adjacent `u32` limbs.
const SHIFT_COMP: u32 = u32::BITS - STEPS;

/// `FP_MODULUS` as 12 little-endian `u32` limbs.
const FP_MODULUS_32: [u32; LIMBS_32] = unpack(montgomery::FP_MODULUS.limbs());

/// `R^2 mod p` as 12 little-endian `u32` limbs.
const FP_R2_32: [u32; LIMBS_32] = unpack(montgomery::FP_MODULUS.r2());

/// `-p[0]^-1 mod 2^32`.
const FP_INVERSE_32: u32 = cast::truncate_u64_to_u32(montgomery::FP_MODULUS.inverse());

/// Splits six `u64` limbs into twelve little-endian `u32` limbs.
const fn unpack(limbs: &[u64; field::FP_LIMBS]) -> [u32; LIMBS_32] {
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
fn pack(limbs: &[u32; LIMBS_32]) -> [u64; field::FP_LIMBS] {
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

/// Runs 30 branchless Bernstein-Yang divsteps on the low 30 bits of `(f, g)`.
#[expect(
    clippy::min_ident_chars,
    clippy::many_single_char_names,
    reason = "f, g, u, v, q, r are the standard Bernstein-Yang safegcd transition variables"
)]
fn divsteps30(mut delta: i32, mut f: u32, mut g: u32) -> (i32, [i32; MATRIX_LEN]) {
    let mut u: i32 = 1;
    let mut v: i32 = 0;
    let mut q: i32 = 0;
    let mut r: i32 = 1;
    for _ in 0..STEPS {
        // reason: `|delta| <= 1,111`, so negation never overflows `i32`.
        let delta_pos = (delta.wrapping_neg() >> 31_u32).cast_unsigned();
        // reason: `g & 1` is 0 or 1; two's-complement negation yields all-zeros or all-ones.
        let g_odd = (g & 1).wrapping_neg();
        let swap = delta_pos & g_odd;
        let swap_i = swap.cast_signed();
        let g_odd_i = g_odd.cast_signed();
        // reason: `|delta| <= 1,111`, so `1 +/- delta` never overflows `i32`.
        delta = (delta ^ swap_i).wrapping_sub(swap_i).wrapping_add(1);

        let add_f = f & g_odd;
        // reason: conditional two's-complement negation on low 30-bit modular state.
        let signed_add_f = (add_f ^ swap).wrapping_sub(swap);
        let next_g = g.wrapping_add(signed_add_f) >> 1_u32;
        f = (f & !swap) | (g & swap);
        g = next_g;

        let add_u = u & g_odd_i;
        // reason: transition matrix entries stay within `[-2^30, 2^30]` across 30 steps.
        let signed_add_u = (add_u ^ swap_i).wrapping_sub(swap_i);
        let next_q = q.wrapping_add(signed_add_u);
        u = ((u & !swap_i) | (q & swap_i)).wrapping_shl(1_u32);
        q = next_q;

        let add_v = v & g_odd_i;
        // reason: transition matrix entries stay within `[-2^30, 2^30]` across 30 steps.
        let signed_add_v = (add_v ^ swap_i).wrapping_sub(swap_i);
        let next_r = r.wrapping_add(signed_add_v);
        v = ((v & !swap_i) | (r & swap_i)).wrapping_shl(1_u32);
        r = next_r;
    }
    (delta, [u, v, q, r])
}

/// Two's-complement negates an `N`-limb `u32` array iff `mask == u32::MAX`.
fn conditional_negate<const N: usize>(value: &[u32; N], mask: u32) -> [u32; N] {
    let mut output = [0_u32; N];
    let mut carry = (mask & 1) != 0;
    // reason: both arrays hold `N` limbs by their types.
    for (slot, &word) in output.iter_mut().zip(value) {
        (*slot, carry) = (word ^ mask).carrying_add(0, carry);
    }
    output
}

/// Multiplies an unsigned 12-limb `u32` value by `factor` via `u32::carrying_mul_add`.
fn mul_unsigned_12(value: &[u32; LIMBS_32], factor: u32) -> [u32; EXT_32] {
    let mut output = [0_u32; EXT_32];
    let mut carry: u32 = 0;
    let [body @ .., top] = &mut output;
    // reason: `body` and `value` both hold `LIMBS_32` limbs.
    for (slot, &word) in body.iter_mut().zip(value) {
        let (prod, next_carry) = word.carrying_mul_add(factor, 0, carry);
        *slot = prod;
        carry = next_carry;
    }
    *top = carry;
    output
}

/// Multiplies signed `coeff` (`|coeff| <= 2^30`) by signed 12-limb `value`.
fn signed_mul_signed_12(coeff: i32, value: &[u32; LIMBS_32]) -> [u32; EXT_32] {
    let coeff_neg = (coeff >> 31_u32).cast_unsigned();
    // reason: `|coeff| <= 2^30`, so `abs(coeff)` fits in `u32`.
    let coeff_abs = (coeff.cast_unsigned() ^ coeff_neg).wrapping_sub(coeff_neg);
    let [.., top] = *value;
    let value_neg = (top.cast_signed() >> 31_u32).cast_unsigned();
    let value_abs = conditional_negate(value, value_neg);
    let prod = mul_unsigned_12(&value_abs, coeff_abs);
    conditional_negate(&prod, coeff_neg ^ value_neg)
}

/// Multiplies signed `coeff` (`|coeff| <= 2^30`) by unsigned 12-limb `value`.
fn signed_mul_unsigned_12(coeff: i32, value: &[u32; LIMBS_32]) -> [u32; EXT_32] {
    let coeff_neg = (coeff >> 31_u32).cast_unsigned();
    // reason: `|coeff| <= 2^30`, so `abs(coeff)` fits in `u32`.
    let coeff_abs = (coeff.cast_unsigned() ^ coeff_neg).wrapping_sub(coeff_neg);
    let prod = mul_unsigned_12(value, coeff_abs);
    conditional_negate(&prod, coeff_neg)
}

/// Adds two 13-limb `u32` values.
fn add_13(left: &[u32; EXT_32], right: &[u32; EXT_32]) -> [u32; EXT_32] {
    let mut output = [0_u32; EXT_32];
    let mut carry = false;
    // reason: all three arrays hold `EXT_32` limbs by their types.
    for ((slot, &left_word), &right_word) in output.iter_mut().zip(left).zip(right) {
        (*slot, carry) = left_word.carrying_add(right_word, carry);
    }
    output
}

/// Shifts a 13-limb `u32` value right by 30 bits into 12 limbs.
fn shr_30(value: &[u32; EXT_32]) -> [u32; LIMBS_32] {
    let mut output = [0_u32; LIMBS_32];
    // reason: `output` has length `LIMBS_32`, matching the 12 adjacent pairs of `EXT_32 = 13`.
    for (slot, &[low, high]) in output.iter_mut().zip(value.array_windows::<2>()) {
        *slot = (low >> STEPS) | (high << SHIFT_COMP);
    }
    output
}

/// Computes `(u * f + v * g) / 2^30` in signed 12-limb two's complement.
#[expect(clippy::min_ident_chars, reason = "u, v, f, g match Bernstein-Yang matrix row")]
fn update_fg_row(u: i32, f: &[u32; LIMBS_32], v: i32, g: &[u32; LIMBS_32]) -> [u32; LIMBS_32] {
    let sum = add_13(&signed_mul_signed_12(u, f), &signed_mul_signed_12(v, g));
    shr_30(&sum)
}

/// Computes `(u * d + v * e) / 2^30 mod p`, canonical in `[0, p)`.
#[expect(clippy::min_ident_chars, reason = "u, v, d, e match Bernstein-Yang matrix row")]
fn update_de_row(u: i32, d: &[u32; LIMBS_32], v: i32, e: &[u32; LIMBS_32]) -> [u32; LIMBS_32] {
    let sum = add_13(&signed_mul_unsigned_12(u, d), &signed_mul_unsigned_12(v, e));
    let [low, ..] = sum;
    // reason: the Montgomery reduction modulo 2^30 intentionally wraps modulo 2^32 before masking.
    let factor = low.wrapping_mul(FP_INVERSE_32) & MASK_30;
    let aligned = add_13(&sum, &mul_unsigned_12(&FP_MODULUS_32, factor));
    let mut shifted = shr_30(&aligned);
    let [.., top] = shifted;
    let is_neg = Choice::from_low_bit(montgomery::low_byte(u64::from(top >> 31_u32)));
    let addend = timing::select(FP_MODULUS_32, [0; LIMBS_32], is_neg);
    let mut carry = false;
    // reason: both arrays hold `LIMBS_32` limbs by their types.
    for (slot, word) in shifted.iter_mut().zip(addend) {
        (*slot, carry) = slot.carrying_add(word, carry);
    }
    let mut diff = [0_u32; LIMBS_32];
    let mut borrow = false;
    // reason: all three arrays hold `LIMBS_32` limbs by their types.
    for ((slot, &word), &modulus_word) in diff.iter_mut().zip(&shifted).zip(&FP_MODULUS_32) {
        (*slot, borrow) = word.borrowing_sub(modulus_word, borrow);
    }
    timing::select(diff, shifted, Choice::from_low_bit(u8::from(!borrow)))
}

/// Returns the Montgomery-form inverse of nonzero `value` in constant time.
#[expect(
    clippy::min_ident_chars,
    clippy::many_single_char_names,
    reason = "f, g, d, e, u, v, q, r are the standard Bernstein-Yang safegcd variables"
)]
pub(crate) fn invert_fp(value: &[u64; field::FP_LIMBS]) -> [u64; field::FP_LIMBS] {
    let mut delta: i32 = 1;
    let mut f = FP_MODULUS_32;
    let mut g = unpack(value);
    let mut d = [0_u32; LIMBS_32];
    let mut e = FP_R2_32;
    for _ in 0..BATCHES {
        let [f0, ..] = f;
        let [g0, ..] = g;
        let (next_delta, [u, v, q, r]) = divsteps30(delta, f0, g0);
        delta = next_delta;
        let next_f = update_fg_row(u, &f, v, &g);
        let next_g = update_fg_row(q, &f, r, &g);
        f = next_f;
        g = next_g;
        let next_d = update_de_row(u, &d, v, &e);
        let next_e = update_de_row(q, &d, r, &e);
        d = next_d;
        e = next_e;
    }
    let d_64 = pack(&d);
    let [.., f_top] = f;
    let neg_f = Choice::from_low_bit(montgomery::low_byte(u64::from(f_top >> 31_u32)));
    let neg_d = montgomery::sub(&[0; field::FP_LIMBS], &d_64, &montgomery::FP_MODULUS);
    timing::select(neg_d, d_64, neg_f)
}
