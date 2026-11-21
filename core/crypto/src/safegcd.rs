//! Constant-time modular inversion via Bernstein-Yang `safegcd` (`divsteps62` on 64-bit targets,
//! `divsteps30` on 32-bit targets).
//!
//! Computes `x^(-1) mod M` (or `0` for `x = 0`) for any odd prime modulus `M < 2^256` and
//! canonical input `0 <= x < M`. For all `M < 2^256`, `divsteps` terminates with `g = 0` in at
//! most 590 steps (Wuille / Bernstein formal bound); this module runs 620 steps (`10 * 62`) on
//! 64-bit targets and 600 steps (`20 * 30`) on 32-bit targets, with no early exit and no
//! secret-dependent branches or memory accesses.

use crate::{cast, wipe};

/// Number of 64-bit words in a 256-bit integer.
pub(crate) const WORDS: usize = 4;

/// Number of signed 62-bit limbs representing a 256-bit integer.
const LIMBS_62: usize = 5;

/// Number of signed 30-bit limbs representing a 256-bit integer.
const LIMBS_30: usize = 9;

/// Divsteps executed per 64-bit batch.
const DIVSTEPS_62: u32 = 62;

/// Number of 62-step batches executed on 64-bit targets (`10 * 62 = 620 >= 590`).
const BATCHES_62: u32 = 10;

/// Divsteps executed per 32-bit batch.
const DIVSTEPS_30: u32 = 30;

/// Number of 30-step batches executed on 32-bit targets (`20 * 30 = 600 >= 590`).
const BATCHES_30: u32 = 20;

/// Precomputed modulus parameters for `safegcd`.
pub(crate) struct Modulus {
    /// Modulus in five signed 62-bit limbs.
    limbs62: [i64; LIMBS_62],
    /// `M * inv62 == 1 (mod 2^62)`.
    inv62: u64,
    /// Modulus in nine signed 30-bit limbs.
    limbs30: [i32; LIMBS_30],
    /// `M * inv30 == 1 (mod 2^30)`.
    inv30: u32,
}

/// Curve25519 field prime `p = 2^255 - 19`.
pub(crate) const CURVE25519_P: Modulus = Modulus::new(
    &[0xFFFF_FFFF_FFFF_FFED, 0xFFFF_FFFF_FFFF_FFFF, 0xFFFF_FFFF_FFFF_FFFF, 0x7FFF_FFFF_FFFF_FFFF],
    0x3943_5E50_D794_35E5,
);

/// secp256k1 field prime `p = 2^256 - 2^32 - 977`.
pub(crate) const SECP256K1_P: Modulus = Modulus::new(
    &[0xFFFF_FFFE_FFFF_FC2F, 0xFFFF_FFFF_FFFF_FFFF, 0xFFFF_FFFF_FFFF_FFFF, 0xFFFF_FFFF_FFFF_FFFF],
    0x27C7_F6E2_2DDA_CACF,
);

/// secp256k1 group order `n`.
pub(crate) const SECP256K1_N: Modulus = Modulus::new(
    &[0xBFD2_5E8C_D036_4141, 0xBAAE_DCE6_AF48_A03B, 0xFFFF_FFFF_FFFF_FFFE, 0xFFFF_FFFF_FFFF_FFFF],
    0x34F2_0099_AA77_4EC1,
);

/// Low 62 bits mask.
const M62_U64: u64 = (1_u64 << 62_u32) - 1;

/// Low 62 bits mask as `i64`.
const M62_I64: i64 = M62_U64.cast_signed();

/// Low 30 bits mask.
const M30_U32: u32 = (1_u32 << 30_u32) - 1;

/// Low 30 bits mask as `i32`.
const M30_I32: i32 = M30_U32.cast_signed();

impl Modulus {
    /// Packs `words` into 62-bit and 30-bit signed limb tables at compile time.
    const fn new(words: &[u64; WORDS], inv62: u64) -> Self {
        Self {
            limbs62: to_signed62(words),
            inv62,
            limbs30: to_signed30(words),
            inv30: cast::truncate_u64_to_u32(inv62) & M30_U32,
        }
    }
}

/// Returns `input^(-1) mod modulus` (or `0` when `input == 0`) in constant time for canonical
/// `0 <= input < M`.
pub(crate) fn invert(input: &[u64; WORDS], modulus: &Modulus) -> [u64; WORDS] {
    if cfg!(target_pointer_width = "32") {
        invert32(input, modulus)
    } else {
        invert64(input, modulus)
    }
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

/// 2x2 transition matrix produced by 62 divsteps.
struct Trans64 {
    /// Entry `(0, 0)`.
    u_val: i64,
    /// Entry `(0, 1)`.
    v_val: i64,
    /// Entry `(1, 0)`.
    q_val: i64,
    /// Entry `(1, 1)`.
    r_val: i64,
}

/// Runs 62 constant-time divsteps starting from `(delta, f0, g0)`.
fn divsteps62(mut delta: i64, f0: u64, g0: u64) -> (i64, Trans64) {
    let mut u_val: u64 = 1;
    let mut v_val: u64 = 0;
    let mut q_val: u64 = 0;
    let mut r_val: u64 = 1;
    let mut f_low = f0;
    let mut g_low = g0;
    for _ in 0..DIVSTEPS_62 {
        // `delta_pos` is all 1s when `delta > 0` (i.e. `-delta < 0`), else 0.
        let delta_pos = (delta.wrapping_neg() >> 63_u32).cast_unsigned();
        let g_odd = (g_low & 1).wrapping_neg();
        let swap = timing::opaque_u64(delta_pos & g_odd);
        let odd = timing::opaque_u64(g_odd);

        let x_val = (f_low ^ swap).wrapping_sub(swap);
        let y_val = (u_val ^ swap).wrapping_sub(swap);
        let z_val = (v_val ^ swap).wrapping_sub(swap);

        let g_next = g_low.wrapping_add(x_val & odd);
        let q_next = q_val.wrapping_add(y_val & odd);
        let r_next = r_val.wrapping_add(z_val & odd);

        f_low = (f_low & !swap) | (g_low & swap);
        u_val = ((u_val & !swap) | (q_val & swap)) << 1_u32;
        v_val = ((v_val & !swap) | (r_val & swap)) << 1_u32;
        let delta_u = delta.cast_unsigned();
        delta = (delta_u ^ swap).wrapping_sub(swap).wrapping_add(1).cast_signed();

        g_low = g_next >> 1_u32;
        q_val = q_next;
        r_val = r_next;
    }
    (
        delta,
        Trans64 {
            u_val: u_val.cast_signed(),
            v_val: v_val.cast_signed(),
            q_val: q_val.cast_signed(),
            r_val: r_val.cast_signed(),
        },
    )
}

/// Evaluates one linear combination `(cu * co_d + cv * co_e + cm * modulus) / 2^62`.
fn linear_comb_de62(
    co_d: &[i64; LIMBS_62],
    co_e: &[i64; LIMBS_62],
    mod_limbs: &[i64; LIMBS_62],
    cu: i64,
    cv: i64,
    cm: i64,
) -> [i64; LIMBS_62] {
    let [d0, d1, d2, d3, d4] = *co_d;
    let [e0, e1, e2, e3, e4] = *co_e;
    let [m0, m1, m2, m3, m4] = *mod_limbs;
    let uw = i128::from(cu);
    let vw = i128::from(cv);
    let mw = i128::from(cm);

    let mut total = uw
        .wrapping_mul(i128::from(d0))
        .wrapping_add(vw.wrapping_mul(i128::from(e0)))
        .wrapping_add(mw.wrapping_mul(i128::from(m0)))
        >> 62_u32;

    total = total
        .wrapping_add(uw.wrapping_mul(i128::from(d1)))
        .wrapping_add(vw.wrapping_mul(i128::from(e1)))
        .wrapping_add(mw.wrapping_mul(i128::from(m1)));
    let n0 = truncate_i128_to_i64(total) & M62_I64;
    total >>= 62_u32;

    total = total
        .wrapping_add(uw.wrapping_mul(i128::from(d2)))
        .wrapping_add(vw.wrapping_mul(i128::from(e2)))
        .wrapping_add(mw.wrapping_mul(i128::from(m2)));
    let n1 = truncate_i128_to_i64(total) & M62_I64;
    total >>= 62_u32;

    total = total
        .wrapping_add(uw.wrapping_mul(i128::from(d3)))
        .wrapping_add(vw.wrapping_mul(i128::from(e3)))
        .wrapping_add(mw.wrapping_mul(i128::from(m3)));
    let n2 = truncate_i128_to_i64(total) & M62_I64;
    total >>= 62_u32;

    total = total
        .wrapping_add(uw.wrapping_mul(i128::from(d4)))
        .wrapping_add(vw.wrapping_mul(i128::from(e4)))
        .wrapping_add(mw.wrapping_mul(i128::from(m4)));
    let n3 = truncate_i128_to_i64(total) & M62_I64;
    let n4 = truncate_i128_to_i64(total >> 62_u32);
    [n0, n1, n2, n3, n4]
}

/// Applies `trans / 2^62` modulo `modulus` to `(co_d, co_e)`, keeping both in `(-2M, M)`.
fn update_de62(
    co_d: &mut [i64; LIMBS_62],
    co_e: &mut [i64; LIMBS_62],
    trans: &Trans64,
    modulus: &Modulus,
) {
    let tu = trans.u_val;
    let tv = trans.v_val;
    let tq = trans.q_val;
    let tr = trans.r_val;
    let d0 = co_d[0];
    let e0 = co_e[0];

    let sd = co_d[4] >> 63_u32;
    let se = co_e[4] >> 63_u32;
    let md_init = (tu & sd).wrapping_add(tv & se);
    let me_init = (tq & sd).wrapping_add(tr & se);

    let cd0 = tu.wrapping_mul(d0).wrapping_add(tv.wrapping_mul(e0)) & M62_I64;
    let ce0 = tq.wrapping_mul(d0).wrapping_add(tr.wrapping_mul(e0)) & M62_I64;

    let md = md_init.wrapping_sub(
        (modulus.inv62.wrapping_mul(cd0.cast_unsigned()).wrapping_add(md_init.cast_unsigned())
            & M62_U64)
            .cast_signed(),
    );
    let me = me_init.wrapping_sub(
        (modulus.inv62.wrapping_mul(ce0.cast_unsigned()).wrapping_add(me_init.cast_unsigned())
            & M62_U64)
            .cast_signed(),
    );

    let next_d = linear_comb_de62(co_d, co_e, &modulus.limbs62, tu, tv, md);
    let next_e = linear_comb_de62(co_d, co_e, &modulus.limbs62, tq, tr, me);
    *co_d = next_d;
    *co_e = next_e;
}

/// Applies `trans / 2^62` to `(val_f, val_g)`.
fn update_fg62(val_f: &mut [i64; LIMBS_62], val_g: &mut [i64; LIMBS_62], trans: &Trans64) {
    let [f0, f1, f2, f3, f4] = *val_f;
    let [g0, g1, g2, g3, g4] = *val_g;
    let uw = i128::from(trans.u_val);
    let vw = i128::from(trans.v_val);
    let qw = i128::from(trans.q_val);
    let rw = i128::from(trans.r_val);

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
    let nf0 = truncate_i128_to_i64(cf) & M62_I64;
    let ng0 = truncate_i128_to_i64(cg) & M62_I64;
    cf >>= 62_u32;
    cg >>= 62_u32;

    cf = cf
        .wrapping_add(uw.wrapping_mul(i128::from(f2)))
        .wrapping_add(vw.wrapping_mul(i128::from(g2)));
    cg = cg
        .wrapping_add(qw.wrapping_mul(i128::from(f2)))
        .wrapping_add(rw.wrapping_mul(i128::from(g2)));
    let nf1 = truncate_i128_to_i64(cf) & M62_I64;
    let ng1 = truncate_i128_to_i64(cg) & M62_I64;
    cf >>= 62_u32;
    cg >>= 62_u32;

    cf = cf
        .wrapping_add(uw.wrapping_mul(i128::from(f3)))
        .wrapping_add(vw.wrapping_mul(i128::from(g3)));
    cg = cg
        .wrapping_add(qw.wrapping_mul(i128::from(f3)))
        .wrapping_add(rw.wrapping_mul(i128::from(g3)));
    let nf2 = truncate_i128_to_i64(cf) & M62_I64;
    let ng2 = truncate_i128_to_i64(cg) & M62_I64;
    cf >>= 62_u32;
    cg >>= 62_u32;

    cf = cf
        .wrapping_add(uw.wrapping_mul(i128::from(f4)))
        .wrapping_add(vw.wrapping_mul(i128::from(g4)));
    cg = cg
        .wrapping_add(qw.wrapping_mul(i128::from(f4)))
        .wrapping_add(rw.wrapping_mul(i128::from(g4)));
    let nf3 = truncate_i128_to_i64(cf) & M62_I64;
    let ng3 = truncate_i128_to_i64(cg) & M62_I64;
    let nf4 = truncate_i128_to_i64(cf >> 62_u32);
    let ng4 = truncate_i128_to_i64(cg >> 62_u32);

    *val_f = [nf0, nf1, nf2, nf3, nf4];
    *val_g = [ng0, ng1, ng2, ng3, ng4];
}

/// Normalizes `co_d in (-2M, M)` into `[0, M)`, negating when `f_neg_mask` is all-ones (`-1`).
fn normalize62(co_d: &mut [i64; LIMBS_62], f_neg_mask: i64, modulus: &[i64; LIMBS_62]) {
    let [m0, m1, m2, m3, m4] = *modulus;
    let [mut d0, mut d1, mut d2, mut d3, mut d4] = *co_d;

    // Step 1: if d < 0, add M so d in (-M, M).
    let cond_add1 = timing::opaque_u64((d4 >> 63_u32).cast_unsigned()).cast_signed();
    d0 = d0.wrapping_add(m0 & cond_add1);
    d1 = d1.wrapping_add(m1 & cond_add1);
    d2 = d2.wrapping_add(m2 & cond_add1);
    d3 = d3.wrapping_add(m3 & cond_add1);
    d4 = d4.wrapping_add(m4 & cond_add1);

    // Step 2: if f < 0, negate d so d still lies in (-M, M).
    let neg_mask = timing::opaque_u64(f_neg_mask.cast_unsigned()).cast_signed();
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
    let cond_add2 = timing::opaque_u64((d4 >> 63_u32).cast_unsigned()).cast_signed();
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
pub(crate) fn invert64(input: &[u64; WORDS], modulus: &Modulus) -> [u64; WORDS] {
    let mut val_f = modulus.limbs62;
    let mut val_g = to_signed62(input);
    let mut co_d = [0_i64; LIMBS_62];
    let mut co_e = [1_i64, 0, 0, 0, 0];
    let mut delta: i64 = 1;
    for _ in 0..BATCHES_62 {
        let (next_delta, trans) =
            divsteps62(delta, val_f[0].cast_unsigned(), val_g[0].cast_unsigned());
        delta = next_delta;
        update_de62(&mut co_d, &mut co_e, &trans, modulus);
        update_fg62(&mut val_f, &mut val_g, &trans);
    }
    let f_neg = val_f[4] >> 63_u32;
    normalize62(&mut co_d, f_neg, &modulus.limbs62);
    let output = from_signed62(&co_d);
    wipe::i64s(&mut val_f);
    wipe::i64s(&mut val_g);
    wipe::i64s(&mut co_d);
    wipe::i64s(&mut co_e);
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

/// 2x2 transition matrix produced by 30 divsteps.
struct Trans32 {
    /// Entry `(0, 0)`.
    u_val: i32,
    /// Entry `(0, 1)`.
    v_val: i32,
    /// Entry `(1, 0)`.
    q_val: i32,
    /// Entry `(1, 1)`.
    r_val: i32,
}

/// Runs 30 constant-time divsteps starting from `(delta, f0, g0)`.
fn divsteps30(mut delta: i32, f0: u32, g0: u32) -> (i32, Trans32) {
    let mut u_val: u32 = 1;
    let mut v_val: u32 = 0;
    let mut q_val: u32 = 0;
    let mut r_val: u32 = 1;
    let mut f_low = f0;
    let mut g_low = g0;
    for _ in 0..DIVSTEPS_30 {
        let delta_pos = (delta.wrapping_neg() >> 31_u32).cast_unsigned();
        let g_odd = (g_low & 1).wrapping_neg();
        let swap = timing::opaque_u32(delta_pos & g_odd);
        let odd = timing::opaque_u32(g_odd);

        let x_val = (f_low ^ swap).wrapping_sub(swap);
        let y_val = (u_val ^ swap).wrapping_sub(swap);
        let z_val = (v_val ^ swap).wrapping_sub(swap);

        let g_next = g_low.wrapping_add(x_val & odd);
        let q_next = q_val.wrapping_add(y_val & odd);
        let r_next = r_val.wrapping_add(z_val & odd);

        f_low = (f_low & !swap) | (g_low & swap);
        u_val = ((u_val & !swap) | (q_val & swap)) << 1_u32;
        v_val = ((v_val & !swap) | (r_val & swap)) << 1_u32;
        let delta_u = delta.cast_unsigned();
        delta = (delta_u ^ swap).wrapping_sub(swap).wrapping_add(1).cast_signed();

        g_low = g_next >> 1_u32;
        q_val = q_next;
        r_val = r_next;
    }
    (
        delta,
        Trans32 {
            u_val: u_val.cast_signed(),
            v_val: v_val.cast_signed(),
            q_val: q_val.cast_signed(),
            r_val: r_val.cast_signed(),
        },
    )
}

/// Applies `trans / 2^30` modulo `modulus` to `(co_d, co_e)`, keeping both in `(-2M, M)`.
fn update_de30(
    co_d: &mut [i32; LIMBS_30],
    co_e: &mut [i32; LIMBS_30],
    trans: &Trans32,
    modulus: &Modulus,
) {
    let tu = trans.u_val;
    let tv = trans.v_val;
    let tq = trans.q_val;
    let tr = trans.r_val;
    let [d0, d_rest @ ..] = *co_d;
    let [e0, e_rest @ ..] = *co_e;
    let [m0, m_rest @ ..] = modulus.limbs30;

    let sd = co_d[8] >> 31_u32;
    let se = co_e[8] >> 31_u32;
    let md_init = (tu & sd).wrapping_add(tv & se);
    let me_init = (tq & sd).wrapping_add(tr & se);

    let cd0 = (tu.wrapping_mul(d0).wrapping_add(tv.wrapping_mul(e0))) & M30_I32;
    let ce0 = (tq.wrapping_mul(d0).wrapping_add(tr.wrapping_mul(e0))) & M30_I32;

    let md = md_init.wrapping_sub(
        (modulus.inv30.wrapping_mul(cd0.cast_unsigned()).wrapping_add(md_init.cast_unsigned())
            & M30_U32)
            .cast_signed(),
    );
    let me = me_init.wrapping_sub(
        (modulus.inv30.wrapping_mul(ce0.cast_unsigned()).wrapping_add(me_init.cast_unsigned())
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

    let mut nd = [0_i32; LIMBS_30];
    let mut ne = [0_i32; LIMBS_30];
    let [nd_low @ .., nd_top] = &mut nd;
    let [ne_low @ .., ne_top] = &mut ne;
    // reason: all five arrays have 8 elements (limbs 1..9).
    for ((((out_d, out_e), di), ei), mi) in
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
    *co_d = nd;
    *co_e = ne;
}

/// Applies `trans / 2^30` to `(val_f, val_g)`.
fn update_fg30(val_f: &mut [i32; LIMBS_30], val_g: &mut [i32; LIMBS_30], trans: &Trans32) {
    let [f0, f_rest @ ..] = *val_f;
    let [g0, g_rest @ ..] = *val_g;
    let uw = i64::from(trans.u_val);
    let vw = i64::from(trans.v_val);
    let qw = i64::from(trans.q_val);
    let rw = i64::from(trans.r_val);

    let mut cf =
        uw.wrapping_mul(i64::from(f0)).wrapping_add(vw.wrapping_mul(i64::from(g0))) >> 30_u32;
    let mut cg =
        qw.wrapping_mul(i64::from(f0)).wrapping_add(rw.wrapping_mul(i64::from(g0))) >> 30_u32;

    let mut nf = [0_i32; LIMBS_30];
    let mut ng = [0_i32; LIMBS_30];
    let [nf_low @ .., nf_top] = &mut nf;
    let [ng_low @ .., ng_top] = &mut ng;
    // reason: all four arrays have 8 elements (limbs 1..9).
    for (((out_f, out_g), fi), gi) in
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
    *val_f = nf;
    *val_g = ng;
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
    let cond_add1 = timing::opaque_u32((co_d[8] >> 31_u32).cast_unsigned()).cast_signed();
    // reason: both arrays hold nine 30-bit limbs.
    for (limb, &mod_limb) in co_d.iter_mut().zip(modulus) {
        *limb = limb.wrapping_add(mod_limb & cond_add1);
    }

    let neg_mask = timing::opaque_u32(f_neg_mask.cast_unsigned()).cast_signed();
    for limb in co_d.iter_mut() {
        *limb = (*limb ^ neg_mask).wrapping_sub(neg_mask);
    }
    carry_30(co_d);

    let cond_add2 = timing::opaque_u32((co_d[8] >> 31_u32).cast_unsigned()).cast_signed();
    // reason: both arrays hold nine 30-bit limbs.
    for (limb, &mod_limb) in co_d.iter_mut().zip(modulus) {
        *limb = limb.wrapping_add(mod_limb & cond_add2);
    }
    carry_30(co_d);
}

/// 32-bit `safegcd` modular inversion (20 batches x 30 divsteps = 600 steps).
// reason: kept out of line so all three moduli share one 32-bit inversion kernel on Cortex-M33.
#[inline(never)]
pub(crate) fn invert32(input: &[u64; WORDS], modulus: &Modulus) -> [u64; WORDS] {
    let mut val_f = modulus.limbs30;
    let mut val_g = to_signed30(input);
    let mut co_d = [0_i32; LIMBS_30];
    let mut co_e = [0_i32; LIMBS_30];
    co_e[0] = 1_i32;
    let mut delta: i32 = 1;
    for _ in 0..BATCHES_30 {
        let (next_delta, trans) =
            divsteps30(delta, val_f[0].cast_unsigned(), val_g[0].cast_unsigned());
        delta = next_delta;
        update_de30(&mut co_d, &mut co_e, &trans, modulus);
        update_fg30(&mut val_f, &mut val_g, &trans);
    }
    let f_neg = val_f[8] >> 31_u32;
    normalize30(&mut co_d, f_neg, &modulus.limbs30);
    let output = from_signed30(&co_d);
    wipe::i32s(&mut val_f);
    wipe::i32s(&mut val_g);
    wipe::i32s(&mut co_d);
    wipe::i32s(&mut co_e);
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

    fn verify_modulus(modulus: &Modulus, mod_words: &[u64; WORDS], seed: u64) {
        assert_eq!(from_signed62(&modulus.limbs62), *mod_words);
        assert_eq!(from_signed30(&modulus.limbs30), *mod_words);
        assert_eq!(
            (mod_words[0].wrapping_mul(modulus.inv62)) & M62_U64,
            1,
            "inv62 must invert M mod 2^62"
        );
        assert_eq!(
            (cast::truncate_u64_to_u32(mod_words[0]).wrapping_mul(modulus.inv30)) & M30_U32,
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
        ];
        for candidate in &mut edges {
            let inv64 = invert64(candidate, modulus);
            let inv32 = invert32(candidate, modulus);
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
            let inv64 = invert64(&candidate, modulus);
            let inv32 = invert32(&candidate, modulus);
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
        verify_modulus(
            &CURVE25519_P,
            &[
                0xFFFF_FFFF_FFFF_FFED,
                0xFFFF_FFFF_FFFF_FFFF,
                0xFFFF_FFFF_FFFF_FFFF,
                0x7FFF_FFFF_FFFF_FFFF,
            ],
            0x5AFE_6CD1_0000_0001,
        );
        verify_modulus(
            &SECP256K1_P,
            &[
                0xFFFF_FFFE_FFFF_FC2F,
                0xFFFF_FFFF_FFFF_FFFF,
                0xFFFF_FFFF_FFFF_FFFF,
                0xFFFF_FFFF_FFFF_FFFF,
            ],
            0x5AFE_6CD1_0000_0002,
        );
        verify_modulus(
            &SECP256K1_N,
            &[
                0xBFD2_5E8C_D036_4141,
                0xBAAE_DCE6_AF48_A03B,
                0xFFFF_FFFF_FFFF_FFFE,
                0xFFFF_FFFF_FFFF_FFFF,
            ],
            0x5AFE_6CD1_0000_0003,
        );
    }
}
