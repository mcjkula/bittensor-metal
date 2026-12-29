//! Constant-time modular inversion via Bernstein-Yang `safegcd` (`divsteps62` on 64-bit targets,
//! `divsteps30` on 32-bit targets) using Pieter Wuille's half-delta (`zeta = -1`) recurrence.
//!
//! Computes `x^(-1) mod M` (or `0` for `x = 0`) for any odd prime modulus `M < 2^256` and
//! canonical input `0 <= x < M`. Under the half-delta recurrence (`zeta = -(delta + 1/2)`),
//! `divsteps` terminates with `g = 0` in at most 590 steps for every `M < 2^256` (Wuille formal
//! bound); this module runs 620 steps (`10 * 62`) on 64-bit targets and 600 steps (`20 * 30`) on
//! 32-bit targets, with no early exit and no secret-dependent branches or memory accesses.

use crate::{cast, wipe};

/// Number of 64-bit words in a 256-bit integer.
pub(crate) const WORDS: usize = 4;

/// Number of signed 62-bit limbs representing a 256-bit integer.
const LIMBS_62: usize = 5;

/// Number of signed 30-bit limbs representing a 256-bit integer.
const LIMBS_30: usize = 9;

/// Entries of a 2x2 divstep transition matrix `[u, v, q, r]`.
const TRANS_ENTRIES: usize = 4;

/// Coefficients `(cu, cv, cm)` in a single `update_de62` linear combination.
const LINEAR_COEFFS: usize = 3;

/// Divsteps executed per 64-bit batch.
const DIVSTEPS_62: u32 = 62;

/// Number of 62-step batches executed on 64-bit targets (`10 * 62 = 620 >= 590`).
const BATCHES_62: u32 = 10;

/// Divsteps executed per 32-bit batch.
const DIVSTEPS_30: u32 = 30;

/// Number of 30-step batches executed on 32-bit targets (`20 * 30 = 600 >= 590`).
const BATCHES_30: u32 = 20;

/// Target-specific `safegcd` modulus representation and inversion kernel.
pub(crate) trait InvertModulus {
    /// Returns `input^(-1) mod self` (or `0` when `input == 0`) in constant time.
    fn invert_words(&self, input: &[u64; WORDS]) -> [u64; WORDS];
}

/// Precomputed 64-bit modulus parameters for `safegcd`.
pub(crate) struct Modulus64 {
    /// Modulus in five signed 62-bit limbs.
    limbs: [i64; LIMBS_62],
    /// `M * inv == 1 (mod 2^62)`.
    inv: u64,
}

/// Precomputed 32-bit modulus parameters for `safegcd`.
pub(crate) struct Modulus32 {
    /// Modulus in nine signed 30-bit limbs.
    limbs: [i32; LIMBS_30],
    /// `M * inv == 1 (mod 2^30)`.
    inv: u32,
}

/// Active-target precomputed modulus parameters for `safegcd`.
#[cfg(not(target_pointer_width = "32"))]
pub(crate) struct Modulus {
    /// 64-bit modulus representation.
    inner: Modulus64,
}

/// Active-target precomputed modulus parameters for `safegcd`.
#[cfg(target_pointer_width = "32")]
pub(crate) struct Modulus {
    /// 32-bit modulus representation.
    inner: Modulus32,
}

/// Canonical words of Curve25519 field prime `p = 2^255 - 19`.
const CURVE25519_P_WORDS: [u64; WORDS] =
    [0xFFFF_FFFF_FFFF_FFED, 0xFFFF_FFFF_FFFF_FFFF, 0xFFFF_FFFF_FFFF_FFFF, 0x7FFF_FFFF_FFFF_FFFF];

/// `CURVE25519_P^(-1) mod 2^62`.
const CURVE25519_P_INV62: u64 = 0x3943_5E50_D794_35E5;

/// Canonical words of secp256k1 field prime `p = 2^256 - 2^32 - 977`.
const SECP256K1_P_WORDS: [u64; WORDS] =
    [0xFFFF_FFFE_FFFF_FC2F, 0xFFFF_FFFF_FFFF_FFFF, 0xFFFF_FFFF_FFFF_FFFF, 0xFFFF_FFFF_FFFF_FFFF];

/// `SECP256K1_P^(-1) mod 2^62`.
const SECP256K1_P_INV62: u64 = 0x27C7_F6E2_2DDA_CACF;

/// Canonical words of secp256k1 group order `n`.
const SECP256K1_N_WORDS: [u64; WORDS] =
    [0xBFD2_5E8C_D036_4141, 0xBAAE_DCE6_AF48_A03B, 0xFFFF_FFFF_FFFF_FFFE, 0xFFFF_FFFF_FFFF_FFFF];

/// `SECP256K1_N^(-1) mod 2^62`.
const SECP256K1_N_INV62: u64 = 0x34F2_0099_AA77_4EC1;

/// Curve25519 field prime `p = 2^255 - 19`.
#[cfg(not(target_pointer_width = "32"))]
pub(crate) const CURVE25519_P: Modulus =
    Modulus { inner: Modulus64::new(&CURVE25519_P_WORDS, CURVE25519_P_INV62) };

/// Curve25519 field prime `p = 2^255 - 19`.
#[cfg(target_pointer_width = "32")]
pub(crate) const CURVE25519_P: Modulus =
    Modulus { inner: Modulus32::new(&CURVE25519_P_WORDS, CURVE25519_P_INV62) };

/// secp256k1 field prime `p = 2^256 - 2^32 - 977`.
#[cfg(not(target_pointer_width = "32"))]
pub(crate) const SECP256K1_P: Modulus =
    Modulus { inner: Modulus64::new(&SECP256K1_P_WORDS, SECP256K1_P_INV62) };

/// secp256k1 field prime `p = 2^256 - 2^32 - 977`.
#[cfg(target_pointer_width = "32")]
pub(crate) const SECP256K1_P: Modulus =
    Modulus { inner: Modulus32::new(&SECP256K1_P_WORDS, SECP256K1_P_INV62) };

/// secp256k1 group order `n`.
#[cfg(not(target_pointer_width = "32"))]
pub(crate) const SECP256K1_N: Modulus =
    Modulus { inner: Modulus64::new(&SECP256K1_N_WORDS, SECP256K1_N_INV62) };

/// secp256k1 group order `n`.
#[cfg(target_pointer_width = "32")]
pub(crate) const SECP256K1_N: Modulus =
    Modulus { inner: Modulus32::new(&SECP256K1_N_WORDS, SECP256K1_N_INV62) };

/// Low 62 bits mask.
const M62_U64: u64 = (1_u64 << 62_u32) - 1;

/// Low 62 bits mask as `i64`.
const M62_I64: i64 = M62_U64.cast_signed();

/// Low 30 bits mask.
const M30_U32: u32 = (1_u32 << 30_u32) - 1;

/// Low 30 bits mask as `i32`.
const M30_I32: i32 = M30_U32.cast_signed();

impl Modulus64 {
    /// Packs `words` into five signed 62-bit limbs at compile time.
    const fn new(words: &[u64; WORDS], inv62: u64) -> Self {
        Self { limbs: to_signed62(words), inv: inv62 }
    }
}

impl Modulus32 {
    /// Packs `words` into nine signed 30-bit limbs at compile time.
    const fn new(words: &[u64; WORDS], inv62: u64) -> Self {
        Self { limbs: to_signed30(words), inv: cast::truncate_u64_to_u32(inv62) & M30_U32 }
    }
}

impl InvertModulus for Modulus64 {
    // laws: unverified -- uses bittensor_timing constant-time mask and barrier primitives
    fn invert_words(&self, input: &[u64; WORDS]) -> [u64; WORDS] {
        invert64(input, self)
    }
}

impl InvertModulus for Modulus32 {
    // laws: unverified -- uses bittensor_timing constant-time mask and barrier primitives
    fn invert_words(&self, input: &[u64; WORDS]) -> [u64; WORDS] {
        invert32(input, self)
    }
}

const _: () = {
    let wide = Modulus64::new(&CURVE25519_P_WORDS, CURVE25519_P_INV62);
    let narrow = Modulus32::new(&CURVE25519_P_WORDS, CURVE25519_P_INV62);
    assert!(
        wide.limbs[0] != 0_i64 && narrow.limbs[0] != 0_i32,
        "both modulus representations keep the odd low limb",
    );
};

/// Returns `input^(-1) mod modulus` (or `0` when `input == 0`) in constant time for canonical
/// `0 <= input < M`.
pub(crate) fn invert(input: &[u64; WORDS], modulus: &Modulus) -> [u64; WORDS] {
    modulus.inner.invert_words(input)
}

/// Converts four little-endian `u64` words into five signed 62-bit limbs.
const fn to_signed62(words: &[u64; WORDS]) -> [i64; LIMBS_62] {
    let [w0, w1, w2, w3] = *words;
    [
        (w0 & M62_U64).cast_signed(),
        (((w0 >> 62_u32) | (w1 << 2_u32)) & M62_U64).cast_signed(),
        (((w1 >> 60_u32) | (w2 << 4_u32)) & M62_U64).cast_signed(),
        (((w2 >> 58_u32) | (w3 << 6_u32)) & M62_U64).cast_signed(),
        (w3 >> 56_u32).cast_signed(),
    ]
}

/// Converts five non-negative canonical 62-bit limbs (`0 <= val < 2^256`) into four `u64` words.
const fn from_signed62(limbs: &[i64; LIMBS_62]) -> [u64; WORDS] {
    let [l0, l1, l2, l3, l4] = *limbs;
    let u0 = l0.cast_unsigned();
    let u1 = l1.cast_unsigned();
    let u2 = l2.cast_unsigned();
    let u3 = l3.cast_unsigned();
    let u4 = l4.cast_unsigned();
    [
        u0 | (u1 << 62_u32),
        (u1 >> 2_u32) | (u2 << 60_u32),
        (u2 >> 4_u32) | (u3 << 58_u32),
        (u3 >> 6_u32) | (u4 << 56_u32),
    ]
}

/// Runs 62 constant-time half-delta divsteps starting from `(zeta, f0, g0)`, writing the
/// 2x2 transition matrix `[u, v, q, r]` into `trans`.
fn divsteps62(mut zeta: i64, f0: u64, g0: u64, trans: &mut [i64; TRANS_ENTRIES]) -> i64 {
    let mut u_val: u64 = 1;
    let mut v_val: u64 = 0;
    let mut q_val: u64 = 0;
    let mut r_val: u64 = 1;
    let mut f_low = f0;
    let mut g_low = g0;
    for _ in 0..DIVSTEPS_62 {
        // `zeta_neg` is all 1s when `zeta < 0` (i.e. `delta = -zeta - 1/2 > 0`), else 0.
        let zeta_neg = (zeta >> 63_u32).cast_unsigned();
        let g_odd = (g_low & 1).wrapping_neg();
        let swap = bittensor_timing::opaque_u64(zeta_neg & g_odd);
        let odd = bittensor_timing::opaque_u64(g_odd);

        let x_val = (f_low ^ swap).wrapping_sub(swap);
        let y_val = (u_val ^ swap).wrapping_sub(swap);
        let z_val = (v_val ^ swap).wrapping_sub(swap);

        let g_next = g_low.wrapping_add(x_val & odd);
        let q_next = q_val.wrapping_add(y_val & odd);
        let r_next = r_val.wrapping_add(z_val & odd);

        f_low = (f_low & !swap) | (g_low & swap);
        u_val = ((u_val & !swap) | (q_val & swap)) << 1_u32;
        v_val = ((v_val & !swap) | (r_val & swap)) << 1_u32;
        zeta = (zeta.cast_unsigned() ^ swap).wrapping_sub(1).cast_signed();

        g_low = g_next >> 1_u32;
        q_val = q_next;
        r_val = r_next;
    }
    let [tu, tv, tq, tr] = trans;
    *tu = u_val.cast_signed();
    *tv = v_val.cast_signed();
    *tq = q_val.cast_signed();
    *tr = r_val.cast_signed();
    zeta
}

/// Evaluates one linear combination `(cu * co_d + cv * co_e + cm * modulus) / 2^62` into `output`.
fn linear_comb_de62_into(
    co_d: &[i64; LIMBS_62],
    co_e: &[i64; LIMBS_62],
    mod_limbs: &[i64; LIMBS_62],
    coeffs: &[i64; LINEAR_COEFFS],
    output: &mut [i64; LIMBS_62],
) {
    let [d0, d1, d2, d3, d4] = *co_d;
    let [e0, e1, e2, e3, e4] = *co_e;
    let [m0, m1, m2, m3, m4] = *mod_limbs;
    let [cu, cv, cm] = *coeffs;
    let uw = i128::from(cu);
    let vw = i128::from(cv);
    let mw = i128::from(cm);
    let [n0, n1, n2, n3, n4] = output;

    let mut total = uw
        .wrapping_mul(i128::from(d0))
        .wrapping_add(vw.wrapping_mul(i128::from(e0)))
        .wrapping_add(mw.wrapping_mul(i128::from(m0)))
        >> 62_u32;

    total = total
        .wrapping_add(uw.wrapping_mul(i128::from(d1)))
        .wrapping_add(vw.wrapping_mul(i128::from(e1)))
        .wrapping_add(mw.wrapping_mul(i128::from(m1)));
    *n0 = truncate_i128_to_i64(total) & M62_I64;
    total >>= 62_u32;

    total = total
        .wrapping_add(uw.wrapping_mul(i128::from(d2)))
        .wrapping_add(vw.wrapping_mul(i128::from(e2)))
        .wrapping_add(mw.wrapping_mul(i128::from(m2)));
    *n1 = truncate_i128_to_i64(total) & M62_I64;
    total >>= 62_u32;

    total = total
        .wrapping_add(uw.wrapping_mul(i128::from(d3)))
        .wrapping_add(vw.wrapping_mul(i128::from(e3)))
        .wrapping_add(mw.wrapping_mul(i128::from(m3)));
    *n2 = truncate_i128_to_i64(total) & M62_I64;
    total >>= 62_u32;

    total = total
        .wrapping_add(uw.wrapping_mul(i128::from(d4)))
        .wrapping_add(vw.wrapping_mul(i128::from(e4)))
        .wrapping_add(mw.wrapping_mul(i128::from(m4)));
    *n3 = truncate_i128_to_i64(total) & M62_I64;
    *n4 = truncate_i128_to_i64(total >> 62_u32);
}

/// Applies `trans / 2^62` modulo `modulus` to `(output_d, output_e)`, keeping both in `(-2M, M)`.
fn update_de62(
    trans: &[i64; TRANS_ENTRIES],
    modulus: &Modulus64,
    scratch: &mut [[i64; LIMBS_62]; 2],
    output_d: &mut [i64; LIMBS_62],
    output_e: &mut [i64; LIMBS_62],
) {
    let [tu, tv, tq, tr] = *trans;
    let d0 = output_d[0];
    let e0 = output_e[0];

    let sd = bittensor_timing::opaque_u64((output_d[4] >> 63_u32).cast_unsigned()).cast_signed();
    let se = bittensor_timing::opaque_u64((output_e[4] >> 63_u32).cast_unsigned()).cast_signed();
    let md_init = (tu & sd).wrapping_add(tv & se);
    let me_init = (tq & sd).wrapping_add(tr & se);

    let cd0 = tu.wrapping_mul(d0).wrapping_add(tv.wrapping_mul(e0)) & M62_I64;
    let ce0 = tq.wrapping_mul(d0).wrapping_add(tr.wrapping_mul(e0)) & M62_I64;

    let md = md_init.wrapping_sub(
        (modulus.inv.wrapping_mul(cd0.cast_unsigned()).wrapping_add(md_init.cast_unsigned())
            & M62_U64)
            .cast_signed(),
    );
    let me = me_init.wrapping_sub(
        (modulus.inv.wrapping_mul(ce0.cast_unsigned()).wrapping_add(me_init.cast_unsigned())
            & M62_U64)
            .cast_signed(),
    );

    let [scratch_d, scratch_e] = scratch;
    linear_comb_de62_into(output_d, output_e, &modulus.limbs, &[tu, tv, md], scratch_d);
    linear_comb_de62_into(output_d, output_e, &modulus.limbs, &[tq, tr, me], scratch_e);
    *output_d = *scratch_d;
    *output_e = *scratch_e;
}

/// Applies `trans / 2^62` to `(val_f, val_g)`.
fn update_fg62(
    val_f: &mut [i64; LIMBS_62],
    val_g: &mut [i64; LIMBS_62],
    trans: &[i64; TRANS_ENTRIES],
) {
    let [f0, f1, f2, f3, f4] = *val_f;
    let [g0, g1, g2, g3, g4] = *val_g;
    let [tu, tv, tq, tr] = *trans;
    let uw = i128::from(tu);
    let vw = i128::from(tv);
    let qw = i128::from(tq);
    let rw = i128::from(tr);
    let [of0, of1, of2, of3, of4] = val_f;
    let [og0, og1, og2, og3, og4] = val_g;

    let mut cf = uw.wrapping_mul(i128::from(f0)).wrapping_add(vw.wrapping_mul(i128::from(g0)));
    let mut cg = qw.wrapping_mul(i128::from(f0)).wrapping_add(rw.wrapping_mul(i128::from(g0)));
    cf >>= 62_u32;
    cg >>= 62_u32;

    cf = cf
        .wrapping_add(uw.wrapping_mul(i128::from(f1)))
        .wrapping_add(vw.wrapping_mul(i128::from(g1)));
    cg = cg
        .wrapping_add(qw.wrapping_mul(i128::from(f1)))
        .wrapping_add(rw.wrapping_mul(i128::from(g1)));
    *of0 = truncate_i128_to_i64(cf) & M62_I64;
    *og0 = truncate_i128_to_i64(cg) & M62_I64;
    cf >>= 62_u32;
    cg >>= 62_u32;

    cf = cf
        .wrapping_add(uw.wrapping_mul(i128::from(f2)))
        .wrapping_add(vw.wrapping_mul(i128::from(g2)));
    cg = cg
        .wrapping_add(qw.wrapping_mul(i128::from(f2)))
        .wrapping_add(rw.wrapping_mul(i128::from(g2)));
    *of1 = truncate_i128_to_i64(cf) & M62_I64;
    *og1 = truncate_i128_to_i64(cg) & M62_I64;
    cf >>= 62_u32;
    cg >>= 62_u32;

    cf = cf
        .wrapping_add(uw.wrapping_mul(i128::from(f3)))
        .wrapping_add(vw.wrapping_mul(i128::from(g3)));
    cg = cg
        .wrapping_add(qw.wrapping_mul(i128::from(f3)))
        .wrapping_add(rw.wrapping_mul(i128::from(g3)));
    *of2 = truncate_i128_to_i64(cf) & M62_I64;
    *og2 = truncate_i128_to_i64(cg) & M62_I64;
    cf >>= 62_u32;
    cg >>= 62_u32;

    cf = cf
        .wrapping_add(uw.wrapping_mul(i128::from(f4)))
        .wrapping_add(vw.wrapping_mul(i128::from(g4)));
    cg = cg
        .wrapping_add(qw.wrapping_mul(i128::from(f4)))
        .wrapping_add(rw.wrapping_mul(i128::from(g4)));
    *of3 = truncate_i128_to_i64(cf) & M62_I64;
    *og3 = truncate_i128_to_i64(cg) & M62_I64;
    *of4 = truncate_i128_to_i64(cf >> 62_u32);
    *og4 = truncate_i128_to_i64(cg >> 62_u32);
}

/// Normalizes `co_d in (-2M, M)` into `[0, M)`, negating when `f_neg_mask` is all-ones (`-1`).
fn normalize62(co_d: &mut [i64; LIMBS_62], f_neg_mask: i64, modulus: &[i64; LIMBS_62]) {
    let [m0, m1, m2, m3, m4] = *modulus;
    let [mut d0, mut d1, mut d2, mut d3, mut d4] = *co_d;

    // Step 1: if d < 0, add M so d in (-M, M).
    let cond_add1 = bittensor_timing::opaque_u64((d4 >> 63_u32).cast_unsigned()).cast_signed();
    d0 = d0.wrapping_add(m0 & cond_add1);
    d1 = d1.wrapping_add(m1 & cond_add1);
    d2 = d2.wrapping_add(m2 & cond_add1);
    d3 = d3.wrapping_add(m3 & cond_add1);
    d4 = d4.wrapping_add(m4 & cond_add1);

    // Step 2: if f < 0, negate d so d still lies in (-M, M).
    let neg_mask = bittensor_timing::opaque_u64(f_neg_mask.cast_unsigned()).cast_signed();
    d0 = (d0 ^ neg_mask).wrapping_sub(neg_mask);
    d1 = (d1 ^ neg_mask).wrapping_sub(neg_mask);
    d2 = (d2 ^ neg_mask).wrapping_sub(neg_mask);
    d3 = (d3 ^ neg_mask).wrapping_sub(neg_mask);
    d4 = (d4 ^ neg_mask).wrapping_sub(neg_mask);

    // Propagate carries so d4 holds the true sign.
    d1 = d1.wrapping_add(d0 >> 62_u32);
    d0 &= M62_I64;
    d2 = d2.wrapping_add(d1 >> 62_u32);
    d1 &= M62_I64;
    d3 = d3.wrapping_add(d2 >> 62_u32);
    d2 &= M62_I64;
    d4 = d4.wrapping_add(d3 >> 62_u32);
    d3 &= M62_I64;

    // Step 3: if d < 0, add M so d in [0, M).
    let cond_add2 = bittensor_timing::opaque_u64((d4 >> 63_u32).cast_unsigned()).cast_signed();
    d0 = d0.wrapping_add(m0 & cond_add2);
    d1 = d1.wrapping_add(m1 & cond_add2);
    d2 = d2.wrapping_add(m2 & cond_add2);
    d3 = d3.wrapping_add(m3 & cond_add2);
    d4 = d4.wrapping_add(m4 & cond_add2);

    // Final carry propagation into canonical non-negative limbs.
    d1 = d1.wrapping_add(d0 >> 62_u32);
    d0 &= M62_I64;
    d2 = d2.wrapping_add(d1 >> 62_u32);
    d1 &= M62_I64;
    d3 = d3.wrapping_add(d2 >> 62_u32);
    d2 &= M62_I64;
    d4 = d4.wrapping_add(d3 >> 62_u32);
    d3 &= M62_I64;

    *co_d = [d0, d1, d2, d3, d4];
}

/// 64-bit `safegcd` modular inversion (10 batches x 62 divsteps = 620 steps).
pub(crate) fn invert64(input: &[u64; WORDS], modulus: &Modulus64) -> [u64; WORDS] {
    let mut val_f = modulus.limbs;
    let mut val_g = to_signed62(input);
    let mut co_d = [0_i64; LIMBS_62];
    let mut co_e = [1_i64, 0, 0, 0, 0];
    let mut scratch = [[0_i64; LIMBS_62]; 2];
    let mut trans = [0_i64; TRANS_ENTRIES];
    let mut zeta: i64 = -1;
    for _ in 0..BATCHES_62 {
        zeta = divsteps62(zeta, val_f[0].cast_unsigned(), val_g[0].cast_unsigned(), &mut trans);
        update_de62(&trans, modulus, &mut scratch, &mut co_d, &mut co_e);
        update_fg62(&mut val_f, &mut val_g, &trans);
    }
    let f_neg = val_f[4] >> 63_u32;
    normalize62(&mut co_d, f_neg, &modulus.limbs);
    let output = from_signed62(&co_d);
    wipe::i64s(&mut val_f);
    wipe::i64s(&mut val_g);
    wipe::i64s(&mut co_d);
    wipe::i64s(&mut co_e);
    wipe::i64s(scratch.as_flattened_mut());
    wipe::i64s(&mut trans);
    output
}

/// Low 64 bits of `value`, interpreted as signed `i64`.
const fn truncate_i128_to_i64(value: i128) -> i64 {
    cast::truncate_u128_to_u64(value.cast_unsigned()).cast_signed()
}

/// Converts four little-endian `u64` words into nine signed 30-bit limbs.
const fn to_signed30(words: &[u64; WORDS]) -> [i32; LIMBS_30] {
    let [w0, w1, w2, w3] = *words;
    let mask = M30_U32;
    [
        (cast::truncate_u64_to_u32(w0) & mask).cast_signed(),
        (cast::truncate_u64_to_u32(w0 >> 30_u32) & mask).cast_signed(),
        (cast::truncate_u64_to_u32((w0 >> 60_u32) | (w1 << 4_u32)) & mask).cast_signed(),
        (cast::truncate_u64_to_u32(w1 >> 26_u32) & mask).cast_signed(),
        (cast::truncate_u64_to_u32((w1 >> 56_u32) | (w2 << 8_u32)) & mask).cast_signed(),
        (cast::truncate_u64_to_u32(w2 >> 22_u32) & mask).cast_signed(),
        (cast::truncate_u64_to_u32((w2 >> 52_u32) | (w3 << 12_u32)) & mask).cast_signed(),
        (cast::truncate_u64_to_u32(w3 >> 18_u32) & mask).cast_signed(),
        cast::truncate_u64_to_u32(w3 >> 48_u32).cast_signed(),
    ]
}

/// Widens `u32` to `u64` in `const fn` without `as` casts.
const fn widen_u32(value: u32) -> u64 {
    let [b0, b1, b2, b3] = value.to_le_bytes();
    u64::from_le_bytes([b0, b1, b2, b3, 0, 0, 0, 0])
}

/// Converts nine non-negative canonical 30-bit limbs (`0 <= val < 2^256`) into four `u64` words.
const fn from_signed30(limbs: &[i32; LIMBS_30]) -> [u64; WORDS] {
    let [l0, l1, l2, l3, l4, l5, l6, l7, l8] = *limbs;
    let u0 = widen_u32(l0.cast_unsigned());
    let u1 = widen_u32(l1.cast_unsigned());
    let u2 = widen_u32(l2.cast_unsigned());
    let u3 = widen_u32(l3.cast_unsigned());
    let u4 = widen_u32(l4.cast_unsigned());
    let u5 = widen_u32(l5.cast_unsigned());
    let u6 = widen_u32(l6.cast_unsigned());
    let u7 = widen_u32(l7.cast_unsigned());
    let u8 = widen_u32(l8.cast_unsigned());
    [
        u0 | (u1 << 30_u32) | (u2 << 60_u32),
        (u2 >> 4_u32) | (u3 << 26_u32) | (u4 << 56_u32),
        (u4 >> 8_u32) | (u5 << 22_u32) | (u6 << 52_u32),
        (u6 >> 12_u32) | (u7 << 18_u32) | (u8 << 48_u32),
    ]
}

/// Runs 30 constant-time half-delta divsteps starting from `(zeta, f0, g0)`, writing the
/// 2x2 transition matrix `[u, v, q, r]` into `trans`.
fn divsteps30(mut zeta: i32, f0: u32, g0: u32, trans: &mut [i32; TRANS_ENTRIES]) -> i32 {
    let mut u_val: u32 = 1;
    let mut v_val: u32 = 0;
    let mut q_val: u32 = 0;
    let mut r_val: u32 = 1;
    let mut f_low = f0;
    let mut g_low = g0;
    for _ in 0..DIVSTEPS_30 {
        let zeta_neg = (zeta >> 31_u32).cast_unsigned();
        let g_odd = (g_low & 1).wrapping_neg();
        let swap = bittensor_timing::opaque_u32(zeta_neg & g_odd);
        let odd = bittensor_timing::opaque_u32(g_odd);

        let x_val = (f_low ^ swap).wrapping_sub(swap);
        let y_val = (u_val ^ swap).wrapping_sub(swap);
        let z_val = (v_val ^ swap).wrapping_sub(swap);

        let g_next = g_low.wrapping_add(x_val & odd);
        let q_next = q_val.wrapping_add(y_val & odd);
        let r_next = r_val.wrapping_add(z_val & odd);

        f_low = (f_low & !swap) | (g_low & swap);
        u_val = ((u_val & !swap) | (q_val & swap)) << 1_u32;
        v_val = ((v_val & !swap) | (r_val & swap)) << 1_u32;
        zeta = (zeta.cast_unsigned() ^ swap).wrapping_sub(1).cast_signed();

        g_low = g_next >> 1_u32;
        q_val = q_next;
        r_val = r_next;
    }
    let [tu, tv, tq, tr] = trans;
    *tu = u_val.cast_signed();
    *tv = v_val.cast_signed();
    *tq = q_val.cast_signed();
    *tr = r_val.cast_signed();
    zeta
}

/// Applies `trans / 2^30` modulo `modulus` to `(output_d, output_e)`, keeping both in `(-2M, M)`.
fn update_de30(
    trans: [i32; TRANS_ENTRIES],
    modulus: &Modulus32,
    scratch: &mut [[i32; LIMBS_30]; 2],
    output_d: &mut [i32; LIMBS_30],
    output_e: &mut [i32; LIMBS_30],
) {
    let [tu, tv, tq, tr] = trans;
    let [d0_ref, d_rest @ ..] = &*output_d;
    let [e0_ref, e_rest @ ..] = &*output_e;
    let [m0_ref, m_rest @ ..] = &modulus.limbs;
    let d0 = *d0_ref;
    let e0 = *e0_ref;
    let m0 = *m0_ref;

    let sd = bittensor_timing::opaque_u32((output_d[8] >> 31_u32).cast_unsigned()).cast_signed();
    let se = bittensor_timing::opaque_u32((output_e[8] >> 31_u32).cast_unsigned()).cast_signed();
    let md_init = (tu & sd).wrapping_add(tv & se);
    let me_init = (tq & sd).wrapping_add(tr & se);

    let cd0 = (tu.wrapping_mul(d0).wrapping_add(tv.wrapping_mul(e0))) & M30_I32;
    let ce0 = (tq.wrapping_mul(d0).wrapping_add(tr.wrapping_mul(e0))) & M30_I32;

    let md = md_init.wrapping_sub(
        (modulus.inv.wrapping_mul(cd0.cast_unsigned()).wrapping_add(md_init.cast_unsigned())
            & M30_U32)
            .cast_signed(),
    );
    let me = me_init.wrapping_sub(
        (modulus.inv.wrapping_mul(ce0.cast_unsigned()).wrapping_add(me_init.cast_unsigned())
            & M30_U32)
            .cast_signed(),
    );

    let uw = i64::from(tu);
    let vw = i64::from(tv);
    let qw = i64::from(tq);
    let rw = i64::from(tr);
    let mdw = i64::from(md);
    let mew = i64::from(me);

    let mut cd = uw
        .wrapping_mul(i64::from(d0))
        .wrapping_add(vw.wrapping_mul(i64::from(e0)))
        .wrapping_add(mdw.wrapping_mul(i64::from(m0)))
        >> 30_u32;
    let mut ce = qw
        .wrapping_mul(i64::from(d0))
        .wrapping_add(rw.wrapping_mul(i64::from(e0)))
        .wrapping_add(mew.wrapping_mul(i64::from(m0)))
        >> 30_u32;

    let [scratch_d, scratch_e] = scratch;
    let [nd_low @ .., nd_top] = scratch_d;
    let [ne_low @ .., ne_top] = scratch_e;
    // reason: all five arrays have 8 elements (limbs 1..9).
    for ((((out_d, out_e), &di), &ei), &mi) in
        nd_low.iter_mut().zip(ne_low.iter_mut()).zip(d_rest).zip(e_rest).zip(m_rest)
    {
        cd = cd
            .wrapping_add(uw.wrapping_mul(i64::from(di)))
            .wrapping_add(vw.wrapping_mul(i64::from(ei)))
            .wrapping_add(mdw.wrapping_mul(i64::from(mi)));
        ce = ce
            .wrapping_add(qw.wrapping_mul(i64::from(di)))
            .wrapping_add(rw.wrapping_mul(i64::from(ei)))
            .wrapping_add(mew.wrapping_mul(i64::from(mi)));
        *out_d = truncate_i64_to_i32(cd) & M30_I32;
        *out_e = truncate_i64_to_i32(ce) & M30_I32;
        cd >>= 30_u32;
        ce >>= 30_u32;
    }
    *nd_top = truncate_i64_to_i32(cd);
    *ne_top = truncate_i64_to_i32(ce);
    *output_d = *scratch_d;
    *output_e = *scratch_e;
}

/// Applies `trans / 2^30` to `(output_f, output_g)`.
fn update_fg30(
    trans: [i32; TRANS_ENTRIES],
    scratch: &mut [[i32; LIMBS_30]; 2],
    output_f: &mut [i32; LIMBS_30],
    output_g: &mut [i32; LIMBS_30],
) {
    let [f0_ref, f_rest @ ..] = &*output_f;
    let [g0_ref, g_rest @ ..] = &*output_g;
    let f0 = *f0_ref;
    let g0 = *g0_ref;
    let [tu, tv, tq, tr] = trans;
    let uw = i64::from(tu);
    let vw = i64::from(tv);
    let qw = i64::from(tq);
    let rw = i64::from(tr);

    let mut cf =
        uw.wrapping_mul(i64::from(f0)).wrapping_add(vw.wrapping_mul(i64::from(g0))) >> 30_u32;
    let mut cg =
        qw.wrapping_mul(i64::from(f0)).wrapping_add(rw.wrapping_mul(i64::from(g0))) >> 30_u32;

    let [scratch_f, scratch_g] = scratch;
    let [nf_low @ .., nf_top] = scratch_f;
    let [ng_low @ .., ng_top] = scratch_g;
    // reason: all four arrays have 8 elements (limbs 1..9).
    for (((out_f, out_g), &fi), &gi) in
        nf_low.iter_mut().zip(ng_low.iter_mut()).zip(f_rest).zip(g_rest)
    {
        cf = cf
            .wrapping_add(uw.wrapping_mul(i64::from(fi)))
            .wrapping_add(vw.wrapping_mul(i64::from(gi)));
        cg = cg
            .wrapping_add(qw.wrapping_mul(i64::from(fi)))
            .wrapping_add(rw.wrapping_mul(i64::from(gi)));
        *out_f = truncate_i64_to_i32(cf) & M30_I32;
        *out_g = truncate_i64_to_i32(cg) & M30_I32;
        cf >>= 30_u32;
        cg >>= 30_u32;
    }
    *nf_top = truncate_i64_to_i32(cf);
    *ng_top = truncate_i64_to_i32(cg);
    *output_f = *scratch_f;
    *output_g = *scratch_g;
}

/// Propagates 30-bit carries across nine signed limbs in place.
fn carry_30(limbs: &mut [i32; LIMBS_30]) {
    let mut carry: i32 = 0;
    let [low @ .., top] = limbs;
    for limb in low {
        let sum = limb.wrapping_add(carry);
        *limb = sum & M30_I32;
        carry = sum >> 30_u32;
    }
    *top = top.wrapping_add(carry);
}

/// Normalizes `co_d in (-2M, M)` into `[0, M)`, negating when `f_neg_mask` is `-1`.
fn normalize30(co_d: &mut [i32; LIMBS_30], f_neg_mask: i32, modulus: &[i32; LIMBS_30]) {
    let cond_add1 = bittensor_timing::opaque_u32((co_d[8] >> 31_u32).cast_unsigned()).cast_signed();
    // reason: both arrays hold nine 30-bit limbs.
    for (limb, &mod_limb) in co_d.iter_mut().zip(modulus) {
        *limb = limb.wrapping_add(mod_limb & cond_add1);
    }

    let neg_mask = bittensor_timing::opaque_u32(f_neg_mask.cast_unsigned()).cast_signed();
    for limb in co_d.iter_mut() {
        *limb = (*limb ^ neg_mask).wrapping_sub(neg_mask);
    }
    carry_30(co_d);

    let cond_add2 = bittensor_timing::opaque_u32((co_d[8] >> 31_u32).cast_unsigned()).cast_signed();
    // reason: both arrays hold nine 30-bit limbs.
    for (limb, &mod_limb) in co_d.iter_mut().zip(modulus) {
        *limb = limb.wrapping_add(mod_limb & cond_add2);
    }
    carry_30(co_d);
}

/// 32-bit `safegcd` modular inversion (20 batches x 30 divsteps = 600 steps).
// reason: kept out of line so all three moduli share one 32-bit inversion kernel on Cortex-M33.
#[inline(never)]
pub(crate) fn invert32(input: &[u64; WORDS], modulus: &Modulus32) -> [u64; WORDS] {
    let mut val_f = modulus.limbs;
    let mut val_g = to_signed30(input);
    let mut co_d = [0_i32; LIMBS_30];
    let mut co_e = [0_i32; LIMBS_30];
    co_e[0] = 1_i32;
    let mut scratch = [[0_i32; LIMBS_30]; 2];
    let mut trans = [0_i32; TRANS_ENTRIES];
    let mut zeta: i32 = -1;
    for _ in 0..BATCHES_30 {
        zeta = divsteps30(zeta, val_f[0].cast_unsigned(), val_g[0].cast_unsigned(), &mut trans);
        update_de30(trans, modulus, &mut scratch, &mut co_d, &mut co_e);
        update_fg30(trans, &mut scratch, &mut val_f, &mut val_g);
    }
    let f_neg = val_f[8] >> 31_u32;
    normalize30(&mut co_d, f_neg, &modulus.limbs);
    let output = from_signed30(&co_d);
    wipe::i32s(&mut val_f);
    wipe::i32s(&mut val_g);
    wipe::i32s(&mut co_d);
    wipe::i32s(&mut co_e);
    wipe::i32s(scratch.as_flattened_mut());
    wipe::i32s(&mut trans);
    output
}

/// Low 32 bits of `value`, interpreted as signed `i32`.
const fn truncate_i64_to_i32(value: i64) -> i32 {
    cast::truncate_u64_to_u32(value.cast_unsigned()).cast_signed()
}

#[cfg(test)]
mod tests {
    use testing::SplitMix64;

    use super::*;

    /// Multiplies `left * right mod modulus` via 512-bit schoolbook product + binary reduction.
    fn ref_mul_mod(
        left: &[u64; WORDS],
        right: &[u64; WORDS],
        mod_words: &[u64; WORDS],
    ) -> [u64; WORDS] {
        let mut prod = [0_u64; 8];
        for (row, &left_word) in left.iter().enumerate() {
            let mut carry = 0_u64;
            for (col, &right_word) in right.iter().enumerate() {
                let (lo, hi) = left_word.carrying_mul_add(right_word, prod[row + col], carry);
                prod[row + col] = lo;
                carry = hi;
            }
            prod[row + 4] = carry;
        }
        let mut rem = [0_u64; 5];
        for word in prod.iter().rev() {
            for shift in (0..64_u32).rev() {
                let bit = (word >> shift) & 1;
                let mut carry = bit;
                for slot in &mut rem {
                    let next = *slot >> 63_u32;
                    *slot = (*slot << 1_u32) | carry;
                    carry = next;
                }
                let mut sub = [0_u64; 5];
                let mut borrow = false;
                for (slot, (rem_word, mod_word)) in
                    sub.iter_mut().zip(rem.iter().zip(mod_words.iter().chain(&[0])))
                {
                    let (diff, borrowed) = rem_word.borrowing_sub(*mod_word, borrow);
                    *slot = diff;
                    borrow = borrowed;
                }
                if !borrow {
                    rem = sub;
                }
            }
        }
        [rem[0], rem[1], rem[2], rem[3]]
    }

    fn sub_one(words: &[u64; WORDS]) -> [u64; WORDS] {
        let mut output = *words;
        let mut borrow = true;
        for word in &mut output {
            let (diff, borrowed) = word.borrowing_sub(0, borrow);
            *word = diff;
            borrow = borrowed;
        }
        output
    }

    fn verify_modulus(
        mod_words: &[u64; WORDS],
        inv62: u64,
        counterexample: &[u64; WORDS],
        seed: u64,
    ) {
        let wide = Modulus64::new(mod_words, inv62);
        let narrow = Modulus32::new(mod_words, inv62);
        assert_eq!(from_signed62(&wide.limbs), *mod_words);
        assert_eq!(from_signed30(&narrow.limbs), *mod_words);
        assert_eq!(
            (mod_words[0].wrapping_mul(wide.inv)) & M62_U64,
            1,
            "inv62 must invert M mod 2^62"
        );
        assert_eq!(
            (cast::truncate_u64_to_u32(mod_words[0]).wrapping_mul(narrow.inv)) & M30_U32,
            1,
            "inv30 must invert M mod 2^30"
        );

        let m_minus_1 = sub_one(mod_words);
        let m_minus_2 = sub_one(&m_minus_1);
        let mut edges = [
            [0_u64; 4],
            [1, 0, 0, 0],
            [2, 0, 0, 0],
            [3, 0, 0, 0],
            [19, 0, 0, 0],
            m_minus_1,
            m_minus_2,
            *counterexample,
        ];
        for candidate in &mut edges {
            let inv64 = invert64(candidate, &wide);
            let inv32 = invert32(candidate, &narrow);
            assert_eq!(inv64, inv32, "64-bit and 32-bit safegcd must match on {candidate:016x?}");
            if *candidate == [0; 4] {
                assert_eq!(inv64, [0; 4]);
            } else {
                assert_eq!(
                    ref_mul_mod(candidate, &inv64, mod_words),
                    [1, 0, 0, 0],
                    "candidate={candidate:016x?}"
                );
            }
        }

        let mut rng = SplitMix64::new(seed);
        for _ in 0..512_u32 {
            let mut candidate = [rng.draw(), rng.draw(), rng.draw(), rng.draw()];
            // Reduce into [0, M) by clearing top bits if needed.
            candidate[3] &= mod_words[3] >> 1_u32;
            let inv64 = invert64(&candidate, &wide);
            let inv32 = invert32(&candidate, &narrow);
            assert_eq!(inv64, inv32);
            if candidate == [0; 4] {
                assert_eq!(inv64, [0; 4]);
            } else {
                assert_eq!(ref_mul_mod(&candidate, &inv64, mod_words), [1, 0, 0, 0]);
            }
        }
    }

    #[test]
    fn safegcd_matches_inverse_on_all_three_moduli_in_both_64_and_32_bit_modes() {
        // Canonical inputs that exceed 620 steps under integer-delta (`delta = 1`)
        // Bernstein-Yang and require half-delta (`zeta = -1`) to converge within 590 steps.
        let curve25519_counterexample = [
            0x71D4_D21B_EBA0_C82A,
            0xA9E1_CFEB_41ED_9885,
            0x7EFF_A32E_CB77_3AE0,
            0x373F_77BC_09A2_D0FB,
        ];
        let secp256k1_p_counterexample = [
            0xB5A0_BE50_65D4_419D,
            0xB240_FB4E_658D_79F5,
            0x3591_3043_34BA_6C93,
            0x6D69_8EA8_DAE6_AA53,
        ];
        let secp256k1_n_counterexample = [
            0xF692_1623_9291_6623,
            0xEC44_5425_9BD0_ACC0,
            0x493A_5AD0_2D22_7A28,
            0x1F63_592F_9C07_D70F,
        ];
        verify_modulus(
            &CURVE25519_P_WORDS,
            CURVE25519_P_INV62,
            &curve25519_counterexample,
            0x5AFE_6CD1_0000_0001,
        );
        verify_modulus(
            &SECP256K1_P_WORDS,
            SECP256K1_P_INV62,
            &secp256k1_p_counterexample,
            0x5AFE_6CD1_0000_0002,
        );
        verify_modulus(
            &SECP256K1_N_WORDS,
            SECP256K1_N_INV62,
            &secp256k1_n_counterexample,
            0x5AFE_6CD1_0000_0003,
        );
    }
}
