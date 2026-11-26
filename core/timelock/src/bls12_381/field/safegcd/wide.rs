//! 64-bit Bernstein-Yang `safegcd` (`divsteps62`, 18 batches = 1,116 steps).

use timing::Choice;

use crate::bls12_381::field::{self, montgomery};

/// Limbs of a 7-limb intermediate signed product (`< 2^447`).
const EXT_LIMBS: usize = field::FP_LIMBS + 1;

/// Entries of a 2x2 Bernstein-Yang transition matrix `[u, v, q, r]`.
const MATRIX_LEN: usize = 4;

/// Divsteps per batch on 64-bit targets.
const STEPS: u32 = 62;

/// Number of 62-step batches (`18 * 62 = 1,116 >= 1,102`).
const BATCHES: usize = 18;

/// Mask for the low 62 bits of a `u64`.
const MASK_62: u64 = (1_u64 << STEPS) - 1;

/// Complementary left-shift for a 62-bit right-shift across adjacent limbs.
const SHIFT_COMP: u32 = u64::BITS - STEPS;

/// Runs 62 branchless Bernstein-Yang divsteps on the low 62 bits of `(f, g)`.
#[expect(
    clippy::min_ident_chars,
    clippy::many_single_char_names,
    reason = "f, g, u, v, q, r are the standard Bernstein-Yang safegcd transition variables"
)]
fn divsteps62(mut delta: i64, mut f: u64, mut g: u64) -> (i64, [i64; MATRIX_LEN]) {
    let mut u: i64 = 1;
    let mut v: i64 = 0;
    let mut q: i64 = 0;
    let mut r: i64 = 1;
    for _ in 0..STEPS {
        // reason: `|delta| <= 1,117`, so negation never overflows `i64`.
        let delta_pos = (delta.wrapping_neg() >> 63_u32).cast_unsigned();
        // reason: `g & 1` is 0 or 1; two's-complement negation yields all-zeros or all-ones.
        let g_odd = (g & 1).wrapping_neg();
        let swap = delta_pos & g_odd;
        let swap_i = swap.cast_signed();
        let g_odd_i = g_odd.cast_signed();
        // reason: `|delta| <= 1,117`, so `1 +/- delta` never overflows `i64`.
        delta = (delta ^ swap_i).wrapping_sub(swap_i).wrapping_add(1);

        let add_f = f & g_odd;
        // reason: conditional two's-complement negation on low 62-bit modular state.
        let signed_add_f = (add_f ^ swap).wrapping_sub(swap);
        let next_g = g.wrapping_add(signed_add_f) >> 1_u32;
        f = (f & !swap) | (g & swap);
        g = next_g;

        let add_u = u & g_odd_i;
        // reason: transition matrix entries stay within `[-2^62, 2^62]` across 62 steps.
        let signed_add_u = (add_u ^ swap_i).wrapping_sub(swap_i);
        let next_q = q.wrapping_add(signed_add_u);
        u = ((u & !swap_i) | (q & swap_i)).wrapping_shl(1_u32);
        q = next_q;

        let add_v = v & g_odd_i;
        // reason: transition matrix entries stay within `[-2^62, 2^62]` across 62 steps.
        let signed_add_v = (add_v ^ swap_i).wrapping_sub(swap_i);
        let next_r = r.wrapping_add(signed_add_v);
        v = ((v & !swap_i) | (r & swap_i)).wrapping_shl(1_u32);
        r = next_r;
    }
    (delta, [u, v, q, r])
}

/// Two's-complement negates an `N`-limb value iff `mask == u64::MAX`.
fn conditional_negate<const N: usize>(value: &[u64; N], mask: u64) -> [u64; N] {
    let mut output = [0_u64; N];
    let mut carry = (mask & 1) != 0;
    // reason: both arrays hold `N` limbs by their types.
    for (slot, &word) in output.iter_mut().zip(value) {
        (*slot, carry) = (word ^ mask).carrying_add(0, carry);
    }
    output
}

/// Multiplies an unsigned 6-limb value by `factor` into 7 limbs.
fn mul_unsigned_6(value: &[u64; field::FP_LIMBS], factor: u64) -> [u64; EXT_LIMBS] {
    let mut output = [0_u64; EXT_LIMBS];
    let mut carry: u64 = 0;
    let [body @ .., top] = &mut output;
    // reason: `body` and `value` both hold `FP_LIMBS` limbs.
    for (slot, &word) in body.iter_mut().zip(value) {
        *slot = montgomery::multiply_accumulate(0, word, factor, &mut carry);
    }
    *top = carry;
    output
}

/// Multiplies signed `coeff` (`|coeff| <= 2^62`) by signed 6-limb `value` (`|value| < 2^381`).
fn signed_mul_signed_6(coeff: i64, value: &[u64; field::FP_LIMBS]) -> [u64; EXT_LIMBS] {
    let coeff_neg = (coeff >> 63_u32).cast_unsigned();
    // reason: `|coeff| <= 2^62`, so `abs(coeff)` fits in `u64`.
    let coeff_abs = (coeff.cast_unsigned() ^ coeff_neg).wrapping_sub(coeff_neg);
    let [.., top] = *value;
    let value_neg = (top.cast_signed() >> 63_u32).cast_unsigned();
    let value_abs = conditional_negate(value, value_neg);
    let prod = mul_unsigned_6(&value_abs, coeff_abs);
    conditional_negate(&prod, coeff_neg ^ value_neg)
}

/// Multiplies signed `coeff` (`|coeff| <= 2^62`) by unsigned 6-limb `value` (`< p`).
fn signed_mul_unsigned_6(coeff: i64, value: &[u64; field::FP_LIMBS]) -> [u64; EXT_LIMBS] {
    let coeff_neg = (coeff >> 63_u32).cast_unsigned();
    // reason: `|coeff| <= 2^62`, so `abs(coeff)` fits in `u64`.
    let coeff_abs = (coeff.cast_unsigned() ^ coeff_neg).wrapping_sub(coeff_neg);
    let prod = mul_unsigned_6(value, coeff_abs);
    conditional_negate(&prod, coeff_neg)
}

/// Adds two 7-limb two's-complement values.
fn add_7(left: &[u64; EXT_LIMBS], right: &[u64; EXT_LIMBS]) -> [u64; EXT_LIMBS] {
    let mut output = [0_u64; EXT_LIMBS];
    let mut carry = false;
    // reason: all three arrays hold `EXT_LIMBS` limbs by their types.
    for ((slot, &left_word), &right_word) in output.iter_mut().zip(left).zip(right) {
        (*slot, carry) = left_word.carrying_add(right_word, carry);
    }
    output
}

/// Shifts an exact-multiple-of-2^62 signed 7-limb value right by 62 bits into 6 signed limbs.
const fn shr_62(value: &[u64; EXT_LIMBS]) -> [u64; field::FP_LIMBS] {
    let [w0, w1, w2, w3, w4, w5, w6] = *value;
    [
        (w0 >> STEPS) | (w1 << SHIFT_COMP),
        (w1 >> STEPS) | (w2 << SHIFT_COMP),
        (w2 >> STEPS) | (w3 << SHIFT_COMP),
        (w3 >> STEPS) | (w4 << SHIFT_COMP),
        (w4 >> STEPS) | (w5 << SHIFT_COMP),
        (w5 >> STEPS) | (w6 << SHIFT_COMP),
    ]
}

/// Computes `(u * f + v * g) / 2^62` in signed 6-limb two's complement.
#[expect(clippy::min_ident_chars, reason = "u, v, f, g match Bernstein-Yang matrix row")]
fn update_fg_row(
    u: i64,
    f: &[u64; field::FP_LIMBS],
    v: i64,
    g: &[u64; field::FP_LIMBS],
) -> [u64; field::FP_LIMBS] {
    let sum = add_7(&signed_mul_signed_6(u, f), &signed_mul_signed_6(v, g));
    shr_62(&sum)
}

/// Computes `(u * d + v * e) / 2^62 mod p`, canonical in `[0, p)`.
#[expect(clippy::min_ident_chars, reason = "u, v, d, e match Bernstein-Yang matrix row")]
fn update_de_row(
    u: i64,
    d: &[u64; field::FP_LIMBS],
    v: i64,
    e: &[u64; field::FP_LIMBS],
) -> [u64; field::FP_LIMBS] {
    let sum = add_7(&signed_mul_unsigned_6(u, d), &signed_mul_unsigned_6(v, e));
    let [low, ..] = sum;
    // reason: the Montgomery reduction modulo 2^62 intentionally wraps modulo 2^64 before masking.
    let factor = low.wrapping_mul(montgomery::FP_MODULUS.inverse()) & MASK_62;
    let aligned = add_7(&sum, &mul_unsigned_6(montgomery::FP_MODULUS.limbs(), factor));
    let shifted = shr_62(&aligned);
    let [.., top] = shifted;
    let is_neg = Choice::from_low_bit(montgomery::low_byte(top >> 63_u32));
    let addend = timing::select(*montgomery::FP_MODULUS.limbs(), [0; field::FP_LIMBS], is_neg);
    let nonneg = montgomery::add_unreduced_fp(&shifted, &addend);
    montgomery::conditional_subtract(&nonneg, &montgomery::FP_MODULUS)
}

/// Returns the Montgomery-form inverse of nonzero `value` in constant time.
#[expect(
    clippy::min_ident_chars,
    clippy::many_single_char_names,
    reason = "f, g, d, e, u, v, q, r are the standard Bernstein-Yang safegcd variables"
)]
pub(crate) fn invert_fp(value: &[u64; field::FP_LIMBS]) -> [u64; field::FP_LIMBS] {
    let mut delta: i64 = 1;
    let mut f = *montgomery::FP_MODULUS.limbs();
    let mut g = *value;
    let mut d = [0_u64; field::FP_LIMBS];
    let mut e = *montgomery::FP_MODULUS.r2();
    for _ in 0..BATCHES {
        let [f0, ..] = f;
        let [g0, ..] = g;
        let (next_delta, [u, v, q, r]) = divsteps62(delta, f0, g0);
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
    let [.., f_top] = f;
    let neg_f = Choice::from_low_bit(montgomery::low_byte(f_top >> 63_u32));
    let neg_d = montgomery::sub(&[0; field::FP_LIMBS], &d, &montgomery::FP_MODULUS);
    timing::select(neg_d, d, neg_f)
}
