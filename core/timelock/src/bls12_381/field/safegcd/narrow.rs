//! 32-bit Bernstein-Yang `safegcd` (`divsteps30`, 37 batches = 1,110 steps) using
//! `u32::carrying_mul_add` (`UMAAL` on Cortex-M33).

use bittensor_timing::Choice;
use zeroize::Zeroize as _;

use crate::bls12_381::field::{self, montgomery};
use crate::wipe;

/// 32-bit limbs of an intermediate signed product (`13 * 32 = 416` bits, `> 411`).
const EXT_32: usize = montgomery::FP_LIMBS_32 + 1;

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

/// `R^2 mod p` as 12 little-endian `u32` limbs.
const FP_R2_32: [u32; montgomery::FP_LIMBS_32] = montgomery::unpack_fp(montgomery::FP_MODULUS.r2());

/// Sign-magnitude decomposition of a signed 12-limb `u32` integer, hoisted once per batch.
struct Signed12 {
    /// Absolute value in 12 unsigned `u32` limbs.
    abs: [u32; montgomery::FP_LIMBS_32],
    /// `u32::MAX` when the original value was negative, `0` otherwise.
    neg_mask: u32,
}

impl Signed12 {
    /// Decomposes two's-complement `value` into sign mask and magnitude without branching.
    fn from_signed(value: &[u32; montgomery::FP_LIMBS_32]) -> Self {
        let [.., top] = *value;
        let neg_mask = (top.cast_signed() >> 31_u32).cast_unsigned();
        Self { abs: conditional_negate(value, neg_mask), neg_mask }
    }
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
fn mul_unsigned_12(value: &[u32; montgomery::FP_LIMBS_32], factor: u32) -> [u32; EXT_32] {
    let mut output = [0_u32; EXT_32];
    let mut carry: u32 = 0;
    let [body @ .., top] = &mut output;
    // reason: `body` and `value` both hold `FP_LIMBS_32` limbs.
    for (slot, &word) in body.iter_mut().zip(value) {
        let (prod, next_carry) = word.carrying_mul_add(factor, 0, carry);
        *slot = prod;
        carry = next_carry;
    }
    *top = carry;
    output
}

/// Multiplies signed `coeff` (`|coeff| <= 2^30`) by pre-decomposed signed 12-limb `value`.
fn signed_mul_decomposed_12(coeff: i32, value: &Signed12) -> [u32; EXT_32] {
    let coeff_neg = (coeff >> 31_u32).cast_unsigned();
    // reason: `|coeff| <= 2^30`, so `abs(coeff)` fits in `u32`.
    let coeff_abs = (coeff.cast_unsigned() ^ coeff_neg).wrapping_sub(coeff_neg);
    let prod = mul_unsigned_12(&value.abs, coeff_abs);
    conditional_negate(&prod, coeff_neg ^ value.neg_mask)
}

/// Multiplies signed `coeff` (`|coeff| <= 2^30`) by unsigned 12-limb `value`.
fn signed_mul_unsigned_12(coeff: i32, value: &[u32; montgomery::FP_LIMBS_32]) -> [u32; EXT_32] {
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
fn shr_30(value: &[u32; EXT_32]) -> [u32; montgomery::FP_LIMBS_32] {
    let mut output = [0_u32; montgomery::FP_LIMBS_32];
    // reason: `output` has length `FP_LIMBS_32`, matching the 12 adjacent pairs of `EXT_32 = 13`.
    for (slot, &[low, high]) in output.iter_mut().zip(value.array_windows::<2>()) {
        *slot = (low >> STEPS) | (high << SHIFT_COMP);
    }
    output
}

/// Computes `(u * f + v * g) / 2^30` in signed 12-limb two's complement.
// reason: keeps the 13-limb signed product arrays off `invert_fp`'s frame on Cortex-M33.
#[inline(never)]
#[expect(clippy::min_ident_chars, reason = "u, v, f, g match Bernstein-Yang matrix row")]
fn update_fg_row(u: i32, f: &Signed12, v: i32, g: &Signed12) -> [u32; montgomery::FP_LIMBS_32] {
    let sum = add_13(&signed_mul_decomposed_12(u, f), &signed_mul_decomposed_12(v, g));
    shr_30(&sum)
}

/// Reduces a 13-limb signed sum modulo `p` after dividing by `2^30`, returning a canonical value
/// in `[0, p)`.
fn reduce_de_sum(sum: &[u32; EXT_32]) -> [u32; montgomery::FP_LIMBS_32] {
    let [low, ..] = *sum;
    // reason: the Montgomery reduction modulo 2^30 intentionally wraps modulo 2^32 before masking.
    let factor = low.wrapping_mul(montgomery::FP_INVERSE_32) & MASK_30;
    let aligned = add_13(sum, &mul_unsigned_12(&montgomery::FP_MODULUS_32, factor));
    let mut shifted = shr_30(&aligned);
    let [.., top] = shifted;
    let is_neg = Choice::from_low_bit(montgomery::low_byte(u64::from(top >> 31_u32)));
    let addend =
        bittensor_timing::select(montgomery::FP_MODULUS_32, [0; montgomery::FP_LIMBS_32], is_neg);
    let mut carry = false;
    // reason: both arrays hold `FP_LIMBS_32` limbs by their types.
    for (slot, word) in shifted.iter_mut().zip(addend) {
        (*slot, carry) = slot.carrying_add(word, carry);
    }
    let mut diff = [0_u32; montgomery::FP_LIMBS_32];
    let mut borrow = false;
    // reason: all three arrays hold `FP_LIMBS_32` limbs by their types.
    for ((slot, &word), &modulus_word) in
        diff.iter_mut().zip(&shifted).zip(&montgomery::FP_MODULUS_32)
    {
        (*slot, borrow) = word.borrowing_sub(modulus_word, borrow);
    }
    bittensor_timing::select(diff, shifted, Choice::from_low_bit(u8::from(!borrow)))
}

/// Computes `(v * e) / 2^30 mod p`, canonical in `[0, p)`, for batch 0 where `d == 0`.
#[expect(clippy::min_ident_chars, reason = "v and e match Bernstein-Yang matrix row")]
fn update_de_single(v: i32, e: &[u32; montgomery::FP_LIMBS_32]) -> [u32; montgomery::FP_LIMBS_32] {
    reduce_de_sum(&signed_mul_unsigned_12(v, e))
}

/// Computes `(u * d + v * e) / 2^30 mod p`, canonical in `[0, p)`.
// reason: keeps the 13-limb signed product and reduction arrays off `invert_fp`'s frame on
// Cortex-M33.
#[inline(never)]
#[expect(clippy::min_ident_chars, reason = "u, v, d, e match Bernstein-Yang matrix row")]
fn update_de_row(
    u: i32,
    d: &[u32; montgomery::FP_LIMBS_32],
    v: i32,
    e: &[u32; montgomery::FP_LIMBS_32],
) -> [u32; montgomery::FP_LIMBS_32] {
    let sum = add_13(&signed_mul_unsigned_12(u, d), &signed_mul_unsigned_12(v, e));
    reduce_de_sum(&sum)
}

/// Returns the Montgomery-form inverse of nonzero `value` in constant time.
#[expect(
    clippy::min_ident_chars,
    clippy::many_single_char_names,
    reason = "f, g, d, e, u, v, q, r are the standard Bernstein-Yang safegcd variables"
)]
pub(crate) fn invert_fp(value: &[u64; field::FP_LIMBS]) -> [u64; field::FP_LIMBS] {
    let mut f = montgomery::FP_MODULUS_32;
    let mut g = montgomery::unpack_fp(value);
    let mut d = [0_u32; montgomery::FP_LIMBS_32];
    let mut e = FP_R2_32;
    let mut delta: i32 = 1;
    let mut f_signed = Signed12 { abs: [0; montgomery::FP_LIMBS_32], neg_mask: 0 };
    let mut g_signed = Signed12 { abs: [0; montgomery::FP_LIMBS_32], neg_mask: 0 };

    for batch in 0..BATCHES {
        let [fl, ..] = f;
        let [gl, ..] = g;
        let (next_delta, [u, v, q, r]) = divsteps30(delta, fl, gl);
        delta = next_delta;
        f_signed = Signed12::from_signed(&f);
        g_signed = Signed12::from_signed(&g);
        f = update_fg_row(u, &f_signed, v, &g_signed);
        let next_d = if batch == 0 { update_de_single(v, &e) } else { update_de_row(u, &d, v, &e) };
        if batch + 1 < BATCHES {
            g = update_fg_row(q, &f_signed, r, &g_signed);
            e = if batch == 0 { update_de_single(r, &e) } else { update_de_row(q, &d, r, &e) };
        }
        d = next_d;
    }

    let mut d_64 = montgomery::pack_fp(&d);
    let [.., f_top] = f;
    let neg_f = Choice::from_low_bit(montgomery::low_byte(u64::from(f_top >> 31_u32)));
    let mut neg_d = montgomery::sub(&[0; field::FP_LIMBS], &d_64, &montgomery::FP_MODULUS);
    let result = bittensor_timing::select(neg_d, d_64, neg_f);
    f.zeroize();
    g.zeroize();
    d.zeroize();
    e.zeroize();
    f_signed.abs.zeroize();
    g_signed.abs.zeroize();
    wipe::words(&mut d_64);
    wipe::words(&mut neg_d);
    result
}
