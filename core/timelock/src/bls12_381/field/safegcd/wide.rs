//! 64-bit Bernstein-Yang `safegcd` (`divsteps62`, 18 batches = 1,116 steps).

use bittensor_timing::Choice;

use crate::bls12_381::field::{self, montgomery};
use crate::wipe;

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

/// Computes `(u * f + v * g) / 2^62` in signed 6-limb two's complement via a single `i128` pass.
#[expect(clippy::min_ident_chars, reason = "u, v, f, g match Bernstein-Yang matrix row")]
fn update_fg_row(
    u: i64,
    f: &[u64; field::FP_LIMBS],
    v: i64,
    g: &[u64; field::FP_LIMBS],
) -> [u64; field::FP_LIMBS] {
    let u_wide = i128::from(u);
    let v_wide = i128::from(v);
    let [f_low @ .., f_top] = *f;
    let [g_low @ .., g_top] = *g;
    let mut sum_limbs = [0_u64; EXT_LIMBS];
    let [body @ .., top5, top6] = &mut sum_limbs;
    let mut carry: i128 = 0;
    // reason: `body`, `f_low`, and `g_low` all hold the 5 unsigned lower limbs.
    for ((slot, fl), gl) in body.iter_mut().zip(f_low).zip(g_low) {
        // reason: `|u| + |v| <= 2^62`, so `|carry + u*fl + v*gl| <= 2^126 < i128::MAX`.
        let sum = carry
            .wrapping_add(u_wide.wrapping_mul(i128::from(fl)))
            .wrapping_add(v_wide.wrapping_mul(i128::from(gl)));
        *slot = montgomery::low_word(sum.cast_unsigned());
        carry = sum >> u64::BITS;
    }
    // reason: top limbs are signed with magnitude `< 2^61`, so `|top| < 2^124`.
    let top = carry
        .wrapping_add(u_wide.wrapping_mul(i128::from(f_top.cast_signed())))
        .wrapping_add(v_wide.wrapping_mul(i128::from(g_top.cast_signed())));
    *top5 = montgomery::low_word(top.cast_unsigned());
    *top6 = montgomery::low_word((top >> u64::BITS).cast_unsigned());
    shr_62(&sum_limbs)
}

/// Finishes `update_de_*`: shifts right by 62 bits and reduces `(-p, 2p)` into `[0, p)`.
fn finish_de(aligned: &[u64; EXT_LIMBS]) -> [u64; field::FP_LIMBS] {
    let shifted = shr_62(aligned);
    let [.., top] = shifted;
    let is_neg = Choice::from_low_bit(montgomery::low_byte(top >> 63_u32));
    let addend =
        bittensor_timing::select(*montgomery::FP_MODULUS.limbs(), [0; field::FP_LIMBS], is_neg);
    let nonneg = montgomery::add_unreduced_fp(&shifted, &addend);
    montgomery::conditional_subtract(&nonneg, &montgomery::FP_MODULUS)
}

/// Computes `(v * e) / 2^62 mod p`, canonical in `[0, p)`, for batch 0 where `d == 0`.
#[expect(clippy::min_ident_chars, reason = "v and e match Bernstein-Yang matrix row")]
fn update_de_single(v: i64, e: &[u64; field::FP_LIMBS]) -> [u64; field::FP_LIMBS] {
    let v_wide = i128::from(v);
    let [e0, e_tail @ ..] = *e;
    let [m0, m_tail @ ..] = *montgomery::FP_MODULUS.limbs();
    // reason: `|v| <= 2^62`, so `|v * e0| < 2^126`.
    let raw0 = v_wide.wrapping_mul(i128::from(e0));
    // reason: the Montgomery reduction modulo 2^62 intentionally wraps modulo 2^64 before masking.
    let factor = montgomery::low_word(raw0.cast_unsigned())
        .wrapping_mul(montgomery::FP_MODULUS.inverse())
        & MASK_62;
    let f_wide = i128::from(factor);
    // reason: `|raw0| < 2^126` and `0 <= factor * m0 < 2^126`, so `sum0` fits `i128`.
    let sum0 = raw0.wrapping_add(f_wide.wrapping_mul(i128::from(m0)));
    let mut sum_limbs = [0_u64; EXT_LIMBS];
    let [first, mid @ .., top] = &mut sum_limbs;
    *first = montgomery::low_word(sum0.cast_unsigned());
    let mut carry = sum0 >> u64::BITS;
    // reason: `mid`, `e_tail`, and `m_tail` all hold `FP_LIMBS - 1` limbs.
    for ((slot, el), ml) in mid.iter_mut().zip(e_tail).zip(m_tail) {
        // reason: `carry in [-2^62, 2^63 - 1]` and `|v| + factor < 2^63`, so `sum` fits `i128`.
        let sum = carry
            .wrapping_add(v_wide.wrapping_mul(i128::from(el)))
            .wrapping_add(f_wide.wrapping_mul(i128::from(ml)));
        *slot = montgomery::low_word(sum.cast_unsigned());
        carry = sum >> u64::BITS;
    }
    *top = montgomery::low_word(carry.cast_unsigned());
    finish_de(&sum_limbs)
}

/// Computes `(u * d + v * e) / 2^62 mod p`, canonical in `[0, p)`, via a fused `i128` pass.
#[expect(clippy::min_ident_chars, reason = "u, v, d, e match Bernstein-Yang matrix row")]
fn update_de_row(
    u: i64,
    d: &[u64; field::FP_LIMBS],
    v: i64,
    e: &[u64; field::FP_LIMBS],
) -> [u64; field::FP_LIMBS] {
    let u_wide = i128::from(u);
    let v_wide = i128::from(v);
    let [d0, d_tail @ ..] = *d;
    let [e0, e_tail @ ..] = *e;
    let [m0, m_tail @ ..] = *montgomery::FP_MODULUS.limbs();
    // reason: `|u| + |v| <= 2^62`, so `|u * d0 + v * e0| < 2^126`.
    let raw0 =
        u_wide.wrapping_mul(i128::from(d0)).wrapping_add(v_wide.wrapping_mul(i128::from(e0)));
    // reason: the Montgomery reduction modulo 2^62 intentionally wraps modulo 2^64 before masking.
    let factor = montgomery::low_word(raw0.cast_unsigned())
        .wrapping_mul(montgomery::FP_MODULUS.inverse())
        & MASK_62;
    let f_wide = i128::from(factor);
    // reason: `|raw0| < 2^126` and `0 <= factor * m0 < 2^126`, so `sum0` fits `i128`.
    let sum0 = raw0.wrapping_add(f_wide.wrapping_mul(i128::from(m0)));
    let mut sum_limbs = [0_u64; EXT_LIMBS];
    let [first, mid @ .., top] = &mut sum_limbs;
    *first = montgomery::low_word(sum0.cast_unsigned());
    let mut carry = sum0 >> u64::BITS;
    // reason: `mid`, `d_tail`, `e_tail`, and `m_tail` all hold `FP_LIMBS - 1` limbs.
    for (((slot, dl), el), ml) in mid.iter_mut().zip(d_tail).zip(e_tail).zip(m_tail) {
        // reason: `carry in [-2^62, 2^63 - 1]` and `|u| + |v| + factor < 2^63`, so `sum` fits `i128`.
        let sum = carry
            .wrapping_add(u_wide.wrapping_mul(i128::from(dl)))
            .wrapping_add(v_wide.wrapping_mul(i128::from(el)))
            .wrapping_add(f_wide.wrapping_mul(i128::from(ml)));
        *slot = montgomery::low_word(sum.cast_unsigned());
        carry = sum >> u64::BITS;
    }
    *top = montgomery::low_word(carry.cast_unsigned());
    finish_de(&sum_limbs)
}

/// Returns the Montgomery-form inverse of nonzero `value` in constant time.
#[expect(
    clippy::min_ident_chars,
    clippy::many_single_char_names,
    reason = "f, g, d, e, u, v, q, r are the standard Bernstein-Yang safegcd variables"
)]
pub(crate) fn invert_fp(value: &[u64; field::FP_LIMBS]) -> [u64; field::FP_LIMBS] {
    let mut f = *montgomery::FP_MODULUS.limbs();
    let mut g = *value;
    let mut e = *montgomery::FP_MODULUS.r2();

    let [f0, ..] = f;
    let [g0, ..] = g;
    let (mut delta, [u0, v0, q0, r0]) = divsteps62(1, f0, g0);
    let next_f0 = update_fg_row(u0, &f, v0, &g);
    let next_g0 = update_fg_row(q0, &f, r0, &g);
    f = next_f0;
    g = next_g0;
    let mut d = update_de_single(v0, &e);
    e = update_de_single(r0, &e);

    for _ in 1..(BATCHES - 1) {
        let [fl, ..] = f;
        let [gl, ..] = g;
        let (next_delta, [u, v, q, r]) = divsteps62(delta, fl, gl);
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

    let [fl, ..] = f;
    let [gl, ..] = g;
    let (_, [u, v, _, _]) = divsteps62(delta, fl, gl);
    f = update_fg_row(u, &f, v, &g);
    d = update_de_row(u, &d, v, &e);

    let [.., f_top] = f;
    let neg_f = Choice::from_low_bit(montgomery::low_byte(f_top >> 63_u32));
    let mut neg_d = montgomery::sub(&[0; field::FP_LIMBS], &d, &montgomery::FP_MODULUS);
    let result = bittensor_timing::select(neg_d, d, neg_f);
    wipe::words(&mut f);
    wipe::words(&mut g);
    wipe::words(&mut d);
    wipe::words(&mut e);
    wipe::words(&mut neg_d);
    result
}
