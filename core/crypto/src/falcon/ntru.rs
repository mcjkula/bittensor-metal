//! NTRU equation solver (`f*G - g*F = q mod X^n + 1`) and orthogonalized-norm check for keygen.

use crate::cast;
use crate::falcon::fxp::{self, Fxr};
use crate::falcon::mp31::{self, SmallPrime};
use crate::falcon::mq;
use crate::falcon::zint31::{self, CrtSignedness, ScaleShift, StridedLayout};

/// Orthogonalized-norm threshold `(1.17 * sqrt(q))^2 * 2^32 = 72_251_709_809_335`.
const MAX_ORTHO_NORM: Fxr = Fxr::from_scaled32(72_251_709_809_335);

/// Small RNS limb counts per recursion depth `0..=10`.
static MOD_SMALL_BL: [usize; 11] = [1, 1, 2, 3, 4, 8, 14, 27, 53, 104, 207];

/// Large (unreduced) RNS limb counts per recursion depth `0..10`.
static MOD_LARGE_BL: [usize; 10] = [1, 2, 3, 6, 11, 21, 40, 78, 155, 308];

/// Minimum depth at which intermediate `(f, g)` are saved, indexed by `logn_top`.
static MIN_SAVE_FG: [u32; 11] = [0, 0, 1, 2, 2, 2, 2, 2, 2, 3, 3];

/// Minimum `logn` at which NTT subtraction is used during Babai reduction.
const MIN_LOGN_FGNTT: u32 = 4;

/// Top-word window width for fixed-point Babai reduction per depth `0..10`.
static WORD_WIN: [usize; 10] = [1, 1, 2, 2, 2, 3, 3, 4, 5, 7];

/// Bits shaved per Babai reduction round, indexed by `logn_top`.
static REDUCE_BITS: [u32; 11] = [16, 16, 16, 16, 16, 16, 16, 16, 16, 13, 11];

/// Maximum Babai reduction rounds per depth (`308 * 31 / 11 ~= 868` at Falcon-1024 depth 9).
const MAX_BABAI_ROUNDS: usize = 2_048;

/// Small-coefficient bound (`[-127, 127]`) for final `(F, G)`.
const MAX_SMALL_COEFF: i32 = 127;

/// Reciprocal multiplier for constant-time division by 31 (`x <= 63_487`).
const DIV31_MAGIC: u32 = 67_651;

/// Shift for constant-time division by 31.
const DIV31_SHIFT: u32 = 21;

/// Bit width of a 32-bit word.
const WORD_BITS: u32 = 32;

/// Sign bit inside a 31-bit limb (`2^30`).
const LIMB_SIGN_BIT: u32 = 0x4000_0000;

/// Bit shift into 32.32 fixed point used for depth-0 Gram division (`2^22`).
const DEPTH0_FXR_SHIFT: u32 = 22;

/// Target bit-length headroom `15 - logn` for fixed-point Babai denominators.
const BABAI_TARGET_BITS: u32 = 15;

/// Default bit step per Babai round when `logn_top` is at maximum degree.
const DEFAULT_REDUCE_BITS: u32 = 11;

/// Selects whether Babai subtraction multiplies directly or via RNS+NTT.
#[derive(Clone, Copy, PartialEq, Eq)]
enum SubMode {
    /// Direct schoolbook polynomial subtraction for small degrees.
    Direct,
    /// RNS+NTT polynomial subtraction for `depth > 1 && logn >= MIN_LOGN_FGNTT`.
    Ntt,
}

/// Returns `(x / 31, x % 31)` for `x <= 63_487`.
#[inline]
const fn divrem31(value: u32) -> (u32, u32) {
    let quot = value.wrapping_mul(DIV31_MAGIC) >> DIV31_SHIFT;
    let rem = value.wrapping_sub(zint31::LIMB_BITS.wrapping_mul(quot));
    (quot, rem)
}

/// Moves `len` words within `slice` from `from_offset` to `to_offset`, handling overlap safely.
fn move_u32s(slice: &mut [u32], from_offset: usize, to_offset: usize, len: usize) {
    if from_offset == to_offset || len == 0 {
        return;
    }
    let Some(src_end) = from_offset.checked_add(len) else { return };
    let Some(max_dest) = slice.len().checked_sub(len) else { return };
    if from_offset > src_end || src_end > slice.len() || to_offset > max_dest {
        return;
    }
    #[expect(
        clippy::disallowed_methods,
        reason = "source range and destination bound are checked above against slice.len()"
    )]
    slice.copy_within(from_offset..src_end, to_offset);
}

/// Copies `source` into equal-length `target`.
#[inline]
fn copy_u32s(target: &mut [u32], source: &[u32]) {
    let Some((prefix, _)) = target.split_at_mut_checked(source.len()) else { return };
    #[expect(
        clippy::disallowed_methods,
        reason = "prefix has source.len() elements: it was cut by split_at_mut_checked above"
    )]
    prefix.copy_from_slice(source);
}

/// Checks whether `(poly_f, poly_g)` has an acceptable orthogonalized norm (`work` >= `2.5 * N`).
pub(crate) fn check_ortho_norm(logn: u32, poly_f: &[i8], poly_g: &[i8], work: &mut [Fxr]) -> bool {
    let degree = 1_usize.wrapping_shl(logn);
    let Some((fx, rest)) = work.split_at_mut_checked(degree) else { return false };
    let Some((gx, inv_norm)) = rest.split_at_mut_checked(degree) else { return false };
    fxp::vect_to_fxr(fx, poly_f);
    fxp::vect_to_fxr(gx, poly_g);
    fxp::vect_fft(logn, fx);
    fxp::vect_fft(logn, gx);
    fxp::vect_invnorm_fft(logn, inv_norm, fx, gx, 0);
    fxp::vect_adj_fft(logn, fx);
    fxp::vect_adj_fft(logn, gx);
    let q_fxr = Fxr::from_i32(mq::MODULUS_U32.cast_signed());
    fxp::vect_mul_realconst(fx, q_fxr);
    fxp::vect_mul_realconst(gx, q_fxr);
    fxp::vect_mul_selfadj_fft(logn, fx, inv_norm);
    fxp::vect_mul_selfadj_fft(logn, gx, inv_norm);
    fxp::vect_ifft(logn, fx);
    fxp::vect_ifft(logn, gx);
    let mut sum = Fxr::ZERO;
    // reason: `fx` and `gx` both have length `degree`.
    for (&f_val, &g_val) in fx.iter().zip(gx.iter()) {
        sum = sum.add(f_val.sqr()).add(g_val.sqr());
    }
    sum.lt(MAX_ORTHO_NORM)
}

/// Computes the maximum bit length among the `2^logn` plain signed `xlen`-limb coefficients.
fn poly_max_bitlength(logn: u32, poly: &[u32], xlen: usize) -> u32 {
    let degree = 1_usize.wrapping_shl(logn);
    let top_base = xlen.wrapping_sub(1).wrapping_shl(logn);
    let mut best_word: u32 = 0;
    let mut best_limb: u32 = 0;
    for coeff in 0..degree {
        let top = poly.get(coeff.wrapping_add(top_base)).copied().unwrap_or(0);
        let sign_mask = (top >> zint31::LIMB_SIGN_SHIFT).wrapping_neg() & zint31::LIMB_MASK;
        let mut cur_word: u32 = 0;
        let mut cur_limb: u32 = 0;
        for limb in 0..xlen {
            let word = poly.get(coeff.wrapping_add(limb.wrapping_shl(logn))).copied().unwrap_or(0)
                ^ sign_mask;
            let nonzero = (word.wrapping_sub(1) >> zint31::LIMB_BITS).wrapping_sub(1);
            cur_word ^= nonzero & (cur_word ^ word);
            cur_limb ^= nonzero & (cur_limb ^ cast::truncate_usize_to_u32(limb));
        }
        let gt_limb = best_limb.wrapping_sub(cur_limb);
        let eq_gt_word = (best_limb ^ cur_limb).wrapping_sub(1) & best_word.wrapping_sub(cur_word);
        let replace = mp31::tbmask(gt_limb | eq_gt_word);
        best_word ^= replace & (best_word ^ cur_word);
        best_limb ^= replace & (best_limb ^ cur_limb);
    }
    zint31::LIMB_BITS.wrapping_mul(best_limb).wrapping_add(zint31::bitlength(best_word))
}

/// Converts a plain signed polynomial (`flen` limbs per coefficient) scaled by `2^-scale` to `Fxr`.
fn poly_big_to_fixed(logn: u32, poly: &[u32], flen: usize, scale: u32, target: &mut [Fxr]) {
    let degree = 1_usize.wrapping_shl(logn);
    if flen == 0 {
        if let Some(active) = target.get_mut(..degree) {
            active.fill(Fxr::ZERO);
        }
        return;
    }
    let (mut sch, mut scl) = divrem31(scale);
    let zero_scl = scl.wrapping_sub(1) >> 5_u32;
    sch = sch.wrapping_sub(zero_scl & 1);
    scl |= zero_scl & zint31::LIMB_BITS;

    let t0 = sch.wrapping_sub(1) & 0xFFFF;
    let t1 = sch & 0xFFFF;
    let t2 = sch.wrapping_add(1) & 0xFFFF;
    let flen_u32 = cast::truncate_usize_to_u32(flen);
    let top_base = flen.wrapping_sub(1).wrapping_shl(logn);
    for coeff in 0..degree {
        let mut w0: u32 = 0;
        let mut w1: u32 = 0;
        let mut w2: u32 = 0;
        for limb in 0..flen {
            let word = poly.get(coeff.wrapping_add(limb.wrapping_shl(logn))).copied().unwrap_or(0);
            let limb_u32 = cast::truncate_usize_to_u32(limb);
            w0 |= word & ((limb_u32 ^ t0).wrapping_sub(1).cast_signed() >> 16_u32).cast_unsigned();
            w1 |= word & ((limb_u32 ^ t1).wrapping_sub(1).cast_signed() >> 16_u32).cast_unsigned();
            w2 |= word & ((limb_u32 ^ t2).wrapping_sub(1).cast_signed() >> 16_u32).cast_unsigned();
        }
        let top = poly.get(coeff.wrapping_add(top_base)).copied().unwrap_or(0);
        let sign_word = (top >> zint31::LIMB_SIGN_SHIFT).wrapping_neg() >> 1_u32;
        let diff_len = flen_u32.wrapping_sub(sch).cast_signed();
        w0 |= sign_word & (diff_len >> zint31::LIMB_BITS).cast_unsigned();
        w1 |= sign_word & (diff_len.wrapping_sub(1) >> zint31::LIMB_BITS).cast_unsigned();
        w2 |= sign_word & (diff_len.wrapping_sub(2) >> zint31::LIMB_BITS).cast_unsigned();
        w2 |= (w2 & LIMB_SIGN_BIT) << 1_u32;
        let low =
            w0.wrapping_shr(scl.wrapping_sub(1)) | w1.wrapping_shl(WORD_BITS.wrapping_sub(scl));
        let high = w1.wrapping_shr(scl) | w2.wrapping_shl(zint31::LIMB_BITS.wrapping_sub(scl));
        if let Some(slot) = target.get_mut(coeff) {
            *slot = Fxr::from_scaled32(u64::from(low) | (u64::from(high) << WORD_BITS));
        }
    }
}

/// Subtracts `small * factor_k * 2^scale` from `big` directly (for small `logn`).
fn poly_sub_scaled(
    logn: u32,
    big: &mut [u32],
    big_len: usize,
    small: &[u32],
    small_len: usize,
    factor_k: &[u32],
    scale: u32,
) {
    if small_len == 0 {
        return;
    }
    let (sch_u32, scl) = divrem31(scale);
    let sch = cast::widen_u32_to_usize(sch_u32);
    if sch >= big_len {
        return;
    }
    let eff_len = small_len.min(big_len.wrapping_sub(sch));
    let shift = ScaleShift::new(sch, scl);
    let degree = 1_usize.wrapping_shl(logn);
    for idx_i in 0..degree {
        let neg_k = factor_k.get(idx_i).copied().unwrap_or(0).wrapping_neg().cast_signed();
        for idx_j in idx_i..degree {
            if let (Some(dst_slice), Some(src_slice)) =
                (big.get_mut(idx_j..), small.get(idx_j.wrapping_sub(idx_i)..))
            {
                zint31::zint_add_scaled_mul_small(
                    dst_slice, big_len, src_slice, eff_len, degree, neg_k, shift,
                );
            }
        }
        let pos_k = neg_k.wrapping_neg();
        for idx_j in 0..idx_i {
            if let (Some(dst_slice), Some(src_slice)) =
                (big.get_mut(idx_j..), small.get(idx_j.wrapping_add(degree).wrapping_sub(idx_i)..))
            {
                zint31::zint_add_scaled_mul_small(
                    dst_slice, big_len, src_slice, eff_len, degree, pos_k, shift,
                );
            }
        }
    }
}

/// Parameters for [`poly_sub_kfg_scaled_ntt`].
#[derive(Clone, Copy)]
struct SubScaledNttParams {
    /// Logarithmic degree at this level (`>= 4`).
    logn: u32,
    /// Limb count of `big_f` and `big_g` (`<= 308`).
    big_len: u32,
    /// Plain limb count of `small` (`<= 207`; `fgt_ntt` uses `small_len + 1` primes).
    small_len: u32,
    /// Bit scale `scale_k`.
    scale: u32,
}

/// Multiplies `k_ntt` pointwise by `small_lane` in NTT domain and transforms back to plain residues
/// in `prod_lane`.
fn ntt_mul_and_intt_lane(
    logn: u32,
    spec: &SmallPrime,
    igm: &[u32],
    k_ntt: &[u32],
    small_lane: &[u32],
    prod_lane: &mut [u32],
) {
    let prime = spec.prime();
    let p0i = spec.p0i();
    let r2 = spec.r2();
    // reason: `prod_lane`, `k_ntt`, and `small_lane` all have length `2^logn`.
    for ((slot, &k_val), &small_val) in prod_lane.iter_mut().zip(k_ntt).zip(small_lane) {
        let prod = mp31::mp_mmul(k_val, small_val, prime, p0i);
        *slot = mp31::mp_mmul(prod, r2, prime, p0i);
    }
    mp31::mp_intt(logn, prod_lane, igm, spec);
}

/// Computes RNS residues `(ft * k, gt * k)` over `tlen` primes into `prod_fkgk` using `scratch`.
fn poly_mul_kfg_rns(
    logn: u32,
    tlen: usize,
    fgt_ntt: &[u32],
    factor_k: &[u32],
    prod_fkgk: &mut [u32],
    scratch: &mut [u32],
) {
    let degree = 1_usize.wrapping_shl(logn);
    let set_words = tlen.wrapping_mul(degree);
    let Some((ft_ntt, gt_ntt)) = fgt_ntt.split_at_checked(set_words) else { return };
    let Some((prod_fk, prod_gk)) = prod_fkgk.split_at_mut_checked(set_words) else { return };
    let Some((gm, rest)) = scratch.split_at_mut_checked(degree) else { return };
    let Some((igm, rest)) = rest.split_at_mut_checked(degree) else { return };
    let Some(k_ntt) = rest.get_mut(..degree) else { return };

    for prime_index in 0..tlen {
        let Some(spec) = mp31::PRIMES.get(prime_index) else { return };
        let prime = spec.prime();
        mp31::mp_mkgmigm(logn, spec, gm, igm);
        // reason: `k_ntt` and `factor_k[..degree]` have length `degree`.
        for (slot, &k_word) in k_ntt.iter_mut().zip(factor_k) {
            *slot = mp31::mp_set(k_word.cast_signed(), prime);
        }
        mp31::mp_ntt(logn, k_ntt, gm, spec);
        let base = prime_index.wrapping_shl(logn);
        let end = base.wrapping_add(degree);
        if let (Some(fs), Some(ff)) = (ft_ntt.get(base..end), prod_fk.get_mut(base..end)) {
            ntt_mul_and_intt_lane(logn, spec, igm, k_ntt, fs, ff);
        }
        if let (Some(gs), Some(gg)) = (gt_ntt.get(base..end), prod_gk.get_mut(base..end)) {
            ntt_mul_and_intt_lane(logn, spec, igm, k_ntt, gs, gg);
        }
    }
}

/// Subtracts `(ft * k * 2^scale, gt * k * 2^scale)` from `(big_f, big_g)` in one fused RNS+NTT
/// and CRT rebuild pass (sharing `mp_mkgmigm`, `mp_ntt(k)`, and `zint_rebuild_crt` product
/// modulus).
fn poly_sub_kfg_scaled_ntt(
    params: SubScaledNttParams,
    big_f: &mut [u32],
    big_g: &mut [u32],
    fgt_ntt: &[u32],
    factor_k: &[u32],
    work: &mut [u32],
) {
    let degree = 1_usize.wrapping_shl(params.logn);
    let big_len = cast::widen_u32_to_usize(params.big_len);
    let tlen = cast::widen_u32_to_usize(params.small_len).wrapping_add(1);
    let set_words = tlen.wrapping_mul(degree);
    let Some((prod_fkgk, scratch)) = work.split_at_mut_checked(set_words.wrapping_mul(2)) else {
        return;
    };

    poly_mul_kfg_rns(params.logn, tlen, fgt_ntt, factor_k, prod_fkgk, scratch);
    zint31::zint_rebuild_crt(prod_fkgk, tlen, degree, 2, CrtSignedness::Signed, scratch);

    let Some((prod_fk, prod_gk)) = prod_fkgk.split_at_checked(set_words) else { return };
    let (sch_u32, scl) = divrem31(params.scale);
    let shift = ScaleShift::new(cast::widen_u32_to_usize(sch_u32), scl);
    for coeff in 0..degree {
        if let (Some(big_entry), Some(fk_entry)) = (big_f.get_mut(coeff..), prod_fk.get(coeff..)) {
            zint31::zint_sub_scaled(big_entry, big_len, fk_entry, tlen, degree, shift);
        }
        if let (Some(big_entry), Some(gk_entry)) = (big_g.get_mut(coeff..), prod_gk.get(coeff..)) {
            zint31::zint_sub_scaled(big_entry, big_len, gk_entry, tlen, degree, shift);
        }
    }
}

/// Converts depth-1 `(big_f, big_g)` from plain (`1` or `2` limbs) into RNS in place.
fn depth1_plain_to_rns(degree: usize, fg_len: usize, big_f: &mut [u32], big_g: &mut [u32]) {
    if fg_len == 1 {
        let prime = mp31::FIRST_PRIME.prime();
        if let Some(active) = big_f.get_mut(..degree) {
            mp31::poly_mp_set(active, prime);
        }
        if let Some(active) = big_g.get_mut(..degree) {
            mp31::poly_mp_set(active, prime);
        }
        return;
    }
    let Some(spec0) = mp31::PRIMES.first() else { return };
    let Some(spec1) = mp31::PRIMES.get(1) else { return };
    let z0 = mp31::mp_half(spec0.r2(), spec0.prime());
    let z1 = mp31::mp_half(spec1.r2(), spec1.prime());
    for poly in [big_f, big_g] {
        let Some((lo_slice, hi_slice)) = poly.split_at_mut_checked(degree) else { return };
        let Some(hi_slice) = hi_slice.get_mut(..degree) else { return };
        // reason: both limb slices have length `degree`.
        for (lo_slot, hi_slot) in lo_slice.iter_mut().zip(hi_slice.iter_mut()) {
            let xl = *lo_slot;
            let xh = *hi_slot | ((*hi_slot & LIMB_SIGN_BIT) << 1_u32);
            let r0 = mp31::mp_add(
                mp31::mp_set_u(xl, spec0.prime()),
                mp31::mp_mmul(
                    mp31::mp_set(xh.cast_signed(), spec0.prime()),
                    z0,
                    spec0.prime(),
                    spec0.p0i(),
                ),
                spec0.prime(),
            );
            let r1 = mp31::mp_add(
                mp31::mp_set_u(xl, spec1.prime()),
                mp31::mp_mmul(
                    mp31::mp_set(xh.cast_signed(), spec1.prime()),
                    z1,
                    spec1.prime(),
                    spec1.p0i(),
                ),
                spec1.prime(),
            );
            *lo_slot = r0;
            *hi_slot = r1;
        }
    }
}

/// Shared prime-lane parameters for [`depth1_sub_norm_poly`].
struct Depth1NormLane<'lane> {
    /// Current depth-1 logarithmic degree (`logn_top - 1`).
    logn: u32,
    /// Active 31-bit RNS prime.
    spec: &'lane SmallPrime,
    /// `R^3 mod p = mp_mmul(r2, r2, p, p0i)`.
    r3: u32,
    /// Scaled NTT representation of `factor_k`.
    k_ntt: &'lane [u32],
    /// Forward NTT twiddle table `gm`.
    gm: &'lane [u32],
}

/// Subtracts `N(small_top) * k_ntt` from `target_ntt` modulo `lane.spec.prime()` at depth 1.
fn depth1_sub_norm_poly(
    lane: &Depth1NormLane<'_>,
    small_top: &[i8],
    target_ntt: &mut [u32],
    t1: &mut [u32],
    t2: &mut [u32],
) {
    let degree = 1_usize.wrapping_shl(lane.logn);
    let half_degree = degree >> 1_u32;
    let prime = lane.spec.prime();
    let p0i = lane.spec.p0i();
    let (pairs, _) = small_top.as_chunks::<2>();
    // reason: `t1`, `t2`, and `pairs[..degree]` all have length `degree`.
    for ((slot_e, slot_o), &[even_c, odd_c]) in t1.iter_mut().zip(t2.iter_mut()).zip(pairs) {
        *slot_e = mp31::mp_set(i32::from(even_c), prime);
        *slot_o = mp31::mp_set(i32::from(odd_c), prime);
    }
    mp31::mp_ntt(lane.logn, t1, lane.gm, lane.spec);
    mp31::mp_ntt(lane.logn, t2, lane.gm, lane.spec);
    for index in 0..half_degree {
        let pair = index.wrapping_shl(1);
        let xe0 = t1.get(pair).copied().unwrap_or(0);
        let xe1 = t1.get(pair.wrapping_add(1)).copied().unwrap_or(0);
        let xo0 = t2.get(pair).copied().unwrap_or(0);
        let xo1 = t2.get(pair.wrapping_add(1)).copied().unwrap_or(0);
        let xv0 = lane.gm.get(index.wrapping_add(half_degree)).copied().unwrap_or(0);
        let xv1 = prime.wrapping_sub(xv0);
        let xf0 = mp31::mp_sub(
            mp31::mp_mmul(xe0, xe0, prime, p0i),
            mp31::mp_mmul(mp31::mp_mmul(xo0, xo0, prime, p0i), xv0, prime, p0i),
            prime,
        );
        let xf1 = mp31::mp_sub(
            mp31::mp_mmul(xe1, xe1, prime, p0i),
            mp31::mp_mmul(mp31::mp_mmul(xo1, xo1, prime, p0i), xv1, prime, p0i),
            prime,
        );
        let k0 = lane.k_ntt.get(pair).copied().unwrap_or(0);
        let k1 = lane.k_ntt.get(pair.wrapping_add(1)).copied().unwrap_or(0);
        let sub0 = mp31::mp_mmul(mp31::mp_mmul(xf0, k0, prime, p0i), lane.r3, prime, p0i);
        let sub1 = mp31::mp_mmul(mp31::mp_mmul(xf1, k1, prime, p0i), lane.r3, prime, p0i);
        if let Some(slot) = target_ntt.get_mut(pair) {
            *slot = mp31::mp_sub(*slot, sub0, prime);
        }
        if let Some(slot) = target_ntt.get_mut(pair.wrapping_add(1)) {
            *slot = mp31::mp_sub(*slot, sub1, prime);
        }
    }
}

/// Rebuilds depth-1 `(big_f, big_g)` from RNS (`1` or `2` primes) back to plain signed base `2^31`.
fn depth1_rns_to_plain(degree: usize, fg_len: usize, big_f: &mut [u32], big_g: &mut [u32]) {
    if fg_len == 1 {
        let prime = mp31::FIRST_PRIME.prime();
        for poly in [big_f, big_g] {
            let Some(active) = poly.get_mut(..degree) else { return };
            for slot in active.iter_mut() {
                *slot = mp31::mp_norm(*slot, prime).cast_unsigned() & zint31::LIMB_MASK;
            }
        }
        return;
    }
    let Some(spec0) = mp31::PRIMES.first() else { return };
    let Some(spec1) = mp31::PRIMES.get(1) else { return };
    let prod_pp = u64::from(spec0.prime()).wrapping_mul(u64::from(spec1.prime()));
    let half_pp = prod_pp >> 1_u32;
    for poly in [big_f, big_g] {
        let Some((lo_slice, hi_slice)) = poly.split_at_mut_checked(degree) else { return };
        let Some(hi_slice) = hi_slice.get_mut(..degree) else { return };
        // reason: both limb slices have length `degree`.
        for (lo_slot, hi_slot) in lo_slice.iter_mut().zip(hi_slice.iter_mut()) {
            let x0 = *lo_slot;
            let x1 = *hi_slot;
            let x0_mod1 = mp31::mp_set_u(x0, spec1.prime());
            let y_val = mp31::mp_mmul(
                mp31::mp_sub(x1, x0_mod1, spec1.prime()),
                spec1.crt_inv(),
                spec1.prime(),
                spec1.p0i(),
            );
            let combined =
                u64::from(x0).wrapping_add(u64::from(spec0.prime()).wrapping_mul(u64::from(y_val)));
            let neg_mask = (half_pp.wrapping_sub(combined) >> 63_u32).wrapping_neg();
            let centered = combined.wrapping_sub(prod_pp & neg_mask);
            *lo_slot = cast::truncate_u64_to_u32(centered) & zint31::LIMB_MASK;
            *hi_slot = cast::truncate_u64_to_u32(centered >> zint31::LIMB_BITS) & zint31::LIMB_MASK;
        }
    }
}

/// Parameters for [`poly_sub_kfg_scaled_depth1`].
struct Depth1SubParams<'key> {
    /// Top-level logarithmic degree.
    logn_top: u32,
    /// Current plain limb count of `(big_f, big_g)` (`1` or `2`).
    fg_len: usize,
    /// Bit shift applied to `factor_k`.
    scale_k: u32,
    /// Top-level secret polynomial `f`.
    poly_f: &'key [i8],
    /// Top-level secret polynomial `g`.
    poly_g: &'key [i8],
}

/// Scales `factor_k` by `2^scale_k` modulo `spec.prime()` into `k_ntt` and transforms into NTT.
fn depth1_scale_k_to_ntt(
    logn: u32,
    scale_k: u32,
    spec: &SmallPrime,
    gm: &[u32],
    factor_k: &[u32],
    k_ntt: &mut [u32],
) {
    let prime = spec.prime();
    let p0i = spec.p0i();
    let r2 = spec.r2();
    let mut scale_val = mp31::mp_mmul(1_u32.wrapping_shl(scale_k & 0x1F), r2, prime, p0i);
    for _ in 0..(scale_k >> 5_u32) {
        scale_val = mp31::mp_mmul(scale_val, r2, prime, p0i);
    }
    // reason: `k_ntt` and `factor_k` both have length `2^logn`.
    for (slot, &k_word) in k_ntt.iter_mut().zip(factor_k) {
        *slot = mp31::mp_mmul(scale_val, mp31::mp_set(k_word.cast_signed(), prime), prime, p0i);
    }
    mp31::mp_ntt(logn, k_ntt, gm, spec);
}

/// Depth-1 specialized Babai subtraction recomputing `N(f)` and `N(g)` dynamically on the fly.
fn poly_sub_kfg_scaled_depth1(
    params: &Depth1SubParams<'_>,
    big_f: &mut [u32],
    big_g: &mut [u32],
    factor_k: &[u32],
    work: &mut [u32],
) {
    let logn = params.logn_top.wrapping_sub(1);
    let degree = 1_usize.wrapping_shl(logn);
    let Some((gm, rest)) = work.split_at_mut_checked(degree) else { return };
    let Some((igm, rest)) = rest.split_at_mut_checked(degree) else { return };
    let Some((k_ntt, rest)) = rest.split_at_mut_checked(degree) else { return };
    let Some((t1, rest)) = rest.split_at_mut_checked(degree) else { return };
    let Some(t2) = rest.get_mut(..degree) else { return };
    let Some(k_active) = factor_k.get(..degree) else { return };

    depth1_plain_to_rns(degree, params.fg_len, big_f, big_g);

    for prime_index in 0..params.fg_len {
        let Some(spec) = mp31::PRIMES.get(prime_index) else { return };
        let r3 = mp31::mp_mmul(spec.r2(), spec.r2(), spec.prime(), spec.p0i());
        mp31::mp_mkgmigm(logn, spec, gm, igm);
        depth1_scale_k_to_ntt(logn, params.scale_k, spec, gm, k_active, k_ntt);

        let base = prime_index.wrapping_shl(logn);
        let Some(f_lane) = big_f.get_mut(base..base.wrapping_add(degree)) else { return };
        let Some(g_lane) = big_g.get_mut(base..base.wrapping_add(degree)) else { return };
        mp31::mp_ntt(logn, f_lane, gm, spec);
        mp31::mp_ntt(logn, g_lane, gm, spec);
        let norm_lane = Depth1NormLane { logn, spec, r3, k_ntt, gm };
        depth1_sub_norm_poly(&norm_lane, params.poly_f, f_lane, t1, t2);
        depth1_sub_norm_poly(&norm_lane, params.poly_g, g_lane, t1, t2);

        mp31::mp_intt(logn, f_lane, igm, spec);
        mp31::mp_intt(logn, g_lane, igm, spec);
    }
    depth1_rns_to_plain(degree, params.fg_len, big_f, big_g);
}

/// Loads `(poly_f, poly_g)` at depth 0 into `work[0..2*N]` in RNS+NTT modulo `FIRST_PRIME`.
fn make_fg_depth0(logn: u32, poly_f: &[i8], poly_g: &[i8], work: &mut [u32]) {
    let degree = 1_usize.wrapping_shl(logn);
    let Some((ft, rest)) = work.split_at_mut_checked(degree) else { return };
    let Some((gt, rest)) = rest.split_at_mut_checked(degree) else { return };
    let Some(gm) = rest.get_mut(..degree) else { return };
    let prime = mp31::FIRST_PRIME.prime();
    mp31::poly_mp_set_small(poly_f, prime, ft);
    mp31::poly_mp_set_small(poly_g, prime, gt);
    mp31::mp_mkgm(logn, &mp31::FIRST_PRIME, gm);
    mp31::mp_ntt(logn, ft, gm, &mp31::FIRST_PRIME);
    mp31::mp_ntt(logn, gt, gm, &mp31::FIRST_PRIME);
}

/// Computes field norms over the existing `slen` primes and inverse-transforms `(fs, gs)`.
fn make_fg_step_existing(
    logn: u32,
    slen: usize,
    fd: &mut [u32],
    gd: &mut [u32],
    fgs: &mut [u32],
    tail: &mut [u32],
) {
    let degree = 1_usize.wrapping_shl(logn);
    let half_degree = degree >> 1_u32;
    let Some((fs, gs)) = fgs.split_at_mut_checked(degree.wrapping_mul(slen)) else { return };
    let Some(igm) = tail.get_mut(..degree) else { return };
    for prime_index in 0..slen {
        let Some(spec) = mp31::PRIMES.get(prime_index) else { return };
        let prime = spec.prime();
        let p0i = spec.p0i();
        let r2 = spec.r2();
        let ks = prime_index.wrapping_mul(degree);
        let kd = prime_index.wrapping_mul(half_degree);
        for index in 0..half_degree {
            let pair = index.wrapping_shl(1);
            let f0 = fs.get(ks.wrapping_add(pair)).copied().unwrap_or(0);
            let f1 = fs.get(ks.wrapping_add(pair).wrapping_add(1)).copied().unwrap_or(0);
            let g0 = gs.get(ks.wrapping_add(pair)).copied().unwrap_or(0);
            let g1 = gs.get(ks.wrapping_add(pair).wrapping_add(1)).copied().unwrap_or(0);
            if let Some(slot) = fd.get_mut(kd.wrapping_add(index)) {
                *slot = mp31::mp_mmul(mp31::mp_mmul(f0, f1, prime, p0i), r2, prime, p0i);
            }
            if let Some(slot) = gd.get_mut(kd.wrapping_add(index)) {
                *slot = mp31::mp_mmul(mp31::mp_mmul(g0, g1, prime, p0i), r2, prime, p0i);
            }
        }
        mp31::mp_mkigm(logn, spec, igm);
        if let Some(f_lane) = fs.get_mut(ks..ks.wrapping_add(degree)) {
            mp31::mp_intt(logn, f_lane, igm, spec);
        }
        if let Some(g_lane) = gs.get_mut(ks..ks.wrapping_add(degree)) {
            mp31::mp_intt(logn, g_lane, igm, spec);
        }
    }
}

/// Reduces one plain signed polynomial modulo `spec`, applies NTT, and writes its field norm.
fn reduce_and_norm_lane(
    logn: u32,
    slen: usize,
    spec: &SmallPrime,
    gm: &[u32],
    src_poly: &[u32],
    dst_lane: &mut [u32],
    scratch: &mut [u32],
) {
    let degree = 1_usize.wrapping_shl(logn);
    let half_degree = degree >> 1_u32;
    let prime = spec.prime();
    let p0i = spec.p0i();
    let r2 = spec.r2();
    let rx = mp31::mp_rx31(cast::truncate_usize_to_u32(slen), prime, p0i, r2);
    let layout = StridedLayout::new(slen, degree);
    for coeff in 0..degree {
        if let (Some(slot), Some(entry)) = (scratch.get_mut(coeff), src_poly.get(coeff..)) {
            *slot = zint31::zint_mod_small_signed(entry, layout, spec, rx);
        }
    }
    mp31::mp_ntt(logn, scratch, gm, spec);
    for index in 0..half_degree {
        let pair = index.wrapping_shl(1);
        let v0 = scratch.get(pair).copied().unwrap_or(0);
        let v1 = scratch.get(pair.wrapping_add(1)).copied().unwrap_or(0);
        if let Some(slot) = dst_lane.get_mut(index) {
            *slot = mp31::mp_mmul(mp31::mp_mmul(v0, v1, prime, p0i), r2, prime, p0i);
        }
    }
}

/// Extends `(fd, gd)` to the additional RNS primes `slen..tlen` via CRT rebuild and NTT.
fn make_fg_step_extra(
    logn: u32,
    slen: usize,
    tlen: usize,
    fd: &mut [u32],
    gd: &mut [u32],
    fgs: &mut [u32],
    tail: &mut [u32],
) {
    let degree = 1_usize.wrapping_shl(logn);
    let half_degree = degree >> 1_u32;
    zint31::zint_rebuild_crt(fgs, slen, degree, 2, CrtSignedness::Signed, tail);
    let Some((fs, gs)) = fgs.split_at_mut_checked(degree.wrapping_mul(slen)) else { return };
    let Some((gm, rest)) = tail.split_at_mut_checked(degree) else { return };
    let Some(t2) = rest.get_mut(..degree) else { return };
    for prime_index in slen..tlen {
        let Some(spec) = mp31::PRIMES.get(prime_index) else { return };
        mp31::mp_mkgm(logn, spec, gm);
        let kd = prime_index.wrapping_mul(half_degree);
        if let Some(fd_lane) = fd.get_mut(kd..kd.wrapping_add(half_degree)) {
            reduce_and_norm_lane(logn, slen, spec, gm, fs, fd_lane, t2);
        }
        if let Some(gd_lane) = gd.get_mut(kd..kd.wrapping_add(half_degree)) {
            reduce_and_norm_lane(logn, slen, spec, gm, gs, gd_lane, t2);
        }
    }
}

/// Computes one field-norm descent step `(f, g) -> (N(f), N(g))` from `depth` to `depth + 1`.
fn make_fg_step(logn_top: u32, depth: u32, work: &mut [u32]) {
    let logn = logn_top.wrapping_sub(depth);
    let degree = 1_usize.wrapping_shl(logn);
    let half_degree = degree >> 1_u32;
    let slen = MOD_SMALL_BL.get(cast::widen_u32_to_usize(depth)).copied().unwrap_or(1);
    let tlen =
        MOD_SMALL_BL.get(cast::widen_u32_to_usize(depth.wrapping_add(1))).copied().unwrap_or(1);

    move_u32s(
        work,
        0,
        half_degree.wrapping_mul(tlen).wrapping_mul(2),
        degree.wrapping_mul(slen).wrapping_mul(2),
    );
    let Some((fd, rest)) = work.split_at_mut_checked(half_degree.wrapping_mul(tlen)) else {
        return;
    };
    let Some((gd, rest)) = rest.split_at_mut_checked(half_degree.wrapping_mul(tlen)) else {
        return;
    };
    let Some((fgs, tail)) = rest.split_at_mut_checked(degree.wrapping_mul(slen).wrapping_mul(2))
    else {
        return;
    };
    make_fg_step_existing(logn, slen, fd, gd, fgs, tail);
    if tlen > slen {
        make_fg_step_extra(logn, slen, tlen, fd, gd, fgs, tail);
    }
}

/// Recomputes `(f, g)` down to `depth` in `work`.
fn make_fg_intermediate(logn_top: u32, poly_f: &[i8], poly_g: &[i8], depth: u32, work: &mut [u32]) {
    make_fg_depth0(logn_top, poly_f, poly_g, work);
    for step in 0..depth {
        make_fg_step(logn_top, step, work);
    }
}

/// Computes `(f, g)` down to the deepest level (`degree = 1`), saving intermediate levels at the
/// tail of `work` and checking invertibility of `poly_f` modulo `FIRST_PRIME`.
fn make_fg_deepest(logn: u32, poly_f: &[i8], poly_g: &[i8], mut work: &mut [u32]) -> bool {
    make_fg_depth0(logn, poly_f, poly_g, work);
    let degree = 1_usize.wrapping_shl(logn);
    let mut zero_flag: u32 = 0;
    if let Some(f_ntt) = work.get(..degree) {
        for &coeff in f_ntt {
            zero_flag |= coeff.wrapping_sub(1);
        }
    }
    let invertible = (zero_flag >> zint31::LIMB_BITS) == 0;
    let min_save = MIN_SAVE_FG.get(cast::widen_u32_to_usize(logn)).copied().unwrap_or(0);
    for step in 0..logn {
        make_fg_step(logn, step, work);
        let next_depth = step.wrapping_add(1);
        if next_depth < logn && next_depth >= min_save {
            let slen = MOD_SMALL_BL.get(cast::widen_u32_to_usize(next_depth)).copied().unwrap_or(1);
            let fglen = slen.wrapping_shl(logn.wrapping_add(1).wrapping_sub(next_depth));
            let save_offset = work.len().wrapping_sub(fglen);
            move_u32s(work, 0, save_offset, fglen);
            let Some((front, _)) = work.split_at_mut_checked(save_offset) else { return false };
            work = front;
        }
    }
    invertible
}

/// Solves the NTRU equation at the deepest level (`Res(f)*G - Res(g)*F = q`).
fn solve_ntru_deepest(logn: u32, poly_f: &[i8], poly_g: &[i8], work: &mut [u32]) -> bool {
    let slen = MOD_SMALL_BL.get(cast::widen_u32_to_usize(logn)).copied().unwrap_or(1);
    if !make_fg_deepest(logn, poly_f, poly_g, work) {
        return false;
    }
    move_u32s(work, 0, slen.wrapping_mul(2), slen.wrapping_mul(2));
    let Some((big_fp, rest)) = work.split_at_mut_checked(slen) else { return false };
    let Some((big_gp, rest)) = rest.split_at_mut_checked(slen) else { return false };
    let Some((fgp, t1)) = rest.split_at_mut_checked(slen.wrapping_mul(2)) else { return false };
    zint31::zint_rebuild_crt(fgp, slen, 1, 2, CrtSignedness::Unsigned, t1);
    let Some((fp, gp)) = fgp.split_at_mut_checked(slen) else { return false };
    if zint31::zint_bezout(big_gp, big_fp, fp, gp, t1) != u32::MAX {
        return false;
    }
    zint31::zint_mul_small(big_fp, mq::MODULUS_U32) == 0
        && zint31::zint_mul_small(big_gp, mq::MODULUS_U32) == 0
}

/// Parameters for one intermediate NTRU level.
#[derive(Clone, Copy)]
struct LevelDims {
    /// Top-level logarithmic degree.
    logn_top: u32,
    /// Current recursion depth (`1..logn_top`).
    depth: u32,
    /// Current logarithmic degree (`logn_top - depth`).
    logn: u32,
    /// Current polynomial degree `2^logn`.
    degree: usize,
    /// Small limb count at this level.
    slen: usize,
    /// Large (unreduced) limb count at this level.
    llen: usize,
    /// Limb count from the deeper level.
    tlen: usize,
}

/// Converts deeper `(Fd, Gd)` into RNS residues stored in the upper halves of `(Ft, Gt)`.
fn lift_fd_gd_to_rns(dims: &LevelDims, work_u32: &mut [u32]) {
    let half_degree = dims.degree >> 1_u32;
    let llen_n = dims.llen.wrapping_mul(dims.degree);
    let slen_n = dims.slen.wrapping_mul(dims.degree);
    let tlen_hn = dims.tlen.wrapping_mul(half_degree);
    let Some((big_ft, after_ft)) = work_u32.split_at_mut_checked(llen_n) else { return };
    let Some((big_gt, after_gt)) = after_ft.split_at_mut_checked(llen_n) else { return };
    let Some((_, after_small)) = after_gt.split_at_mut_checked(slen_n.wrapping_mul(2)) else {
        return;
    };
    let Some((fd, after_fd)) = after_small.split_at_mut_checked(tlen_hn) else { return };
    let Some(gd) = after_fd.get(..tlen_hn) else { return };

    let tlen_u32 = cast::truncate_usize_to_u32(dims.tlen);
    let layout = StridedLayout::new(dims.tlen, half_degree);
    for prime_index in 0..dims.llen {
        let Some(spec) = mp31::PRIMES.get(prime_index) else { return };
        let rx = mp31::mp_rx31(tlen_u32, spec.prime(), spec.p0i(), spec.r2());
        let base = prime_index.wrapping_mul(dims.degree).wrapping_add(half_degree);
        for coeff in 0..half_degree {
            if let (Some(slot), Some(entry)) =
                (big_ft.get_mut(base.wrapping_add(coeff)), fd.get(coeff..))
            {
                *slot = zint31::zint_mod_small_signed(entry, layout, spec, rx);
            }
            if let (Some(slot), Some(entry)) =
                (big_gt.get_mut(base.wrapping_add(coeff)), gd.get(coeff..))
            {
                *slot = zint31::zint_mod_small_signed(entry, layout, spec, rx);
            }
        }
    }
}

/// Loads `(fx, gx)` in NTT form for `prime_index`, inverse-transforming stored `(ft, gt)` lanes.
fn lift_fg_load_lane(
    dims: &LevelDims,
    prime_index: usize,
    spec: &SmallPrime,
    fgt_small: &mut [u32],
    scratch: &mut [u32],
) {
    let slen_n = dims.slen.wrapping_mul(dims.degree);
    let Some((ft, gt)) = fgt_small.split_at_mut_checked(slen_n) else { return };
    let Some((gm, after_gm)) = scratch.split_at_mut_checked(dims.degree) else { return };
    let Some((igm, after_igm)) = after_gm.split_at_mut_checked(dims.degree) else { return };
    let Some((fx, after_fx)) = after_igm.split_at_mut_checked(dims.degree) else { return };
    let Some(gx) = after_fx.get_mut(..dims.degree) else { return };

    mp31::mp_mkgmigm(dims.logn, spec, gm, igm);
    let lane_base = prime_index.wrapping_mul(dims.degree);
    if prime_index < dims.slen {
        if let Some(f_lane) = ft.get_mut(lane_base..lane_base.wrapping_add(dims.degree)) {
            copy_u32s(fx, f_lane);
            mp31::mp_intt(dims.logn, f_lane, igm, spec);
        }
        if let Some(g_lane) = gt.get_mut(lane_base..lane_base.wrapping_add(dims.degree)) {
            copy_u32s(gx, g_lane);
            mp31::mp_intt(dims.logn, g_lane, igm, spec);
        }
        return;
    }

    let slen_u32 = cast::truncate_usize_to_u32(dims.slen);
    let small_layout = StridedLayout::new(dims.slen, dims.degree);
    let rx = mp31::mp_rx31(slen_u32, spec.prime(), spec.p0i(), spec.r2());
    for coeff in 0..dims.degree {
        if let (Some(slot), Some(entry)) = (fx.get_mut(coeff), ft.get(coeff..)) {
            *slot = zint31::zint_mod_small_signed(entry, small_layout, spec, rx);
        }
        if let (Some(slot), Some(entry)) = (gx.get_mut(coeff), gt.get(coeff..)) {
            *slot = zint31::zint_mod_small_signed(entry, small_layout, spec, rx);
        }
    }
    mp31::mp_ntt(dims.logn, fx, gm, spec);
    mp31::mp_ntt(dims.logn, gx, gm, spec);
}

/// Lifts one RNS prime lane of `(Ft, Gt)` from its half-degree residue using loaded `(fx, gx)`.
fn lift_fg_combine_lane(
    dims: &LevelDims,
    prime_index: usize,
    spec: &SmallPrime,
    fgt_big: &mut [u32],
    scratch: &[u32],
) {
    let half_degree = dims.degree >> 1_u32;
    let llen_n = dims.llen.wrapping_mul(dims.degree);
    let Some((big_ft, big_gt)) = fgt_big.split_at_mut_checked(llen_n) else { return };
    let Some((gm, after_gm)) = scratch.split_at_checked(dims.degree) else { return };
    let Some((igm, after_igm)) = after_gm.split_at_checked(dims.degree) else { return };
    let Some((fx, after_fx)) = after_igm.split_at_checked(dims.degree) else { return };
    let Some(gx) = after_fx.get(..dims.degree) else { return };

    let prime = spec.prime();
    let p0i = spec.p0i();
    let r2 = spec.r2();
    let lane_base = prime_index.wrapping_mul(dims.degree);
    let hi_base = lane_base.wrapping_add(half_degree);
    if let Some(ft_hi) = big_ft.get_mut(hi_base..hi_base.wrapping_add(half_degree)) {
        mp31::mp_ntt(dims.logn.wrapping_sub(1), ft_hi, gm, spec);
    }
    if let Some(gt_hi) = big_gt.get_mut(hi_base..hi_base.wrapping_add(half_degree)) {
        mp31::mp_ntt(dims.logn.wrapping_sub(1), gt_hi, gm, spec);
    }
    for index in 0..half_degree {
        let pair = index.wrapping_shl(1);
        let fa = fx.get(pair).copied().unwrap_or(0);
        let fb = fx.get(pair.wrapping_add(1)).copied().unwrap_or(0);
        let ga = gx.get(pair).copied().unwrap_or(0);
        let gb = gx.get(pair.wrapping_add(1)).copied().unwrap_or(0);
        let mfp = mp31::mp_mmul(
            big_ft.get(hi_base.wrapping_add(index)).copied().unwrap_or(0),
            r2,
            prime,
            p0i,
        );
        let mgp = mp31::mp_mmul(
            big_gt.get(hi_base.wrapping_add(index)).copied().unwrap_or(0),
            r2,
            prime,
            p0i,
        );
        if let Some(slot) = big_ft.get_mut(lane_base.wrapping_add(pair)) {
            *slot = mp31::mp_mmul(gb, mfp, prime, p0i);
        }
        if let Some(slot) = big_ft.get_mut(lane_base.wrapping_add(pair).wrapping_add(1)) {
            *slot = mp31::mp_mmul(ga, mfp, prime, p0i);
        }
        if let Some(slot) = big_gt.get_mut(lane_base.wrapping_add(pair)) {
            *slot = mp31::mp_mmul(fb, mgp, prime, p0i);
        }
        if let Some(slot) = big_gt.get_mut(lane_base.wrapping_add(pair).wrapping_add(1)) {
            *slot = mp31::mp_mmul(fa, mgp, prime, p0i);
        }
    }
    if let Some(ft_lane) = big_ft.get_mut(lane_base..lane_base.wrapping_add(dims.degree)) {
        mp31::mp_intt(dims.logn, ft_lane, igm, spec);
    }
    if let Some(gt_lane) = big_gt.get_mut(lane_base..lane_base.wrapping_add(dims.degree)) {
        mp31::mp_intt(dims.logn, gt_lane, igm, spec);
    }
}

/// Lifts `(F', G')` from `depth + 1` to unreduced plain `(Ft, Gt)` and plain `(ft, gt)` at `dims`.
fn lift_intermediate_fg(dims: &LevelDims, work_u32: &mut [u32]) {
    let half_degree = dims.degree >> 1_u32;
    let llen_n = dims.llen.wrapping_mul(dims.degree);
    let slen_n = dims.slen.wrapping_mul(dims.degree);
    let tlen_hn = dims.tlen.wrapping_mul(half_degree);

    move_u32s(work_u32, 0, llen_n.wrapping_add(slen_n).wrapping_mul(2), tlen_hn.wrapping_mul(2));
    move_u32s(work_u32, tlen_hn.wrapping_mul(2), llen_n.wrapping_mul(2), slen_n.wrapping_mul(2));
    lift_fd_gd_to_rns(dims, work_u32);

    let Some((fgt_big, rest)) = work_u32.split_at_mut_checked(llen_n.wrapping_mul(2)) else {
        return;
    };
    let Some((fgt_small, scratch)) = rest.split_at_mut_checked(slen_n.wrapping_mul(2)) else {
        return;
    };
    for prime_index in 0..dims.llen {
        let Some(spec) = mp31::PRIMES.get(prime_index) else { return };
        lift_fg_load_lane(dims, prime_index, spec, fgt_small, scratch);
        lift_fg_combine_lane(dims, prime_index, spec, fgt_big, scratch);
        if prime_index.wrapping_add(1) == dims.slen {
            zint31::zint_rebuild_crt(
                fgt_small,
                dims.slen,
                dims.degree,
                2,
                CrtSignedness::Signed,
                scratch,
            );
        }
    }
    zint31::zint_rebuild_crt(fgt_big, dims.llen, dims.degree, 2, CrtSignedness::Signed, scratch);
}

/// Prepares fixed-point Babai reduction denominators in `work_fxr[0..2*N]`, returning `scale_x`.
fn prepare_babai_fxr(
    dims: &LevelDims,
    slen_adj: usize,
    blen: usize,
    rlen: usize,
    work_u32: &[u32],
    work_fxr: &mut [Fxr],
) -> u32 {
    let half_degree = dims.degree >> 1_u32;
    let fgt_start = dims.llen.wrapping_mul(dims.degree).wrapping_mul(2);
    let Some(fgt) = work_u32.get(fgt_start..) else { return 0 };
    let Some((ft, gt)) = fgt.split_at_checked(slen_adj.wrapping_mul(dims.degree)) else { return 0 };
    let Some((rt3, rest)) = work_fxr.split_at_mut_checked(dims.degree) else { return 0 };
    let Some((rt4, rt1)) = rest.split_at_mut_checked(dims.degree) else { return 0 };

    let top_offset = blen.wrapping_mul(dims.degree);
    let Some(ft_top) = ft.get(top_offset..) else { return 0 };
    let Some(gt_top) = gt.get(top_offset..) else { return 0 };
    let scale_xf = poly_max_bitlength(dims.logn, ft_top, rlen);
    let scale_xg = poly_max_bitlength(dims.logn, gt_top, rlen);
    let scale_x =
        scale_xf ^ ((scale_xf ^ scale_xg) & mp31::tbmask(scale_xf.wrapping_sub(scale_xg)));
    let target_t = BABAI_TARGET_BITS.wrapping_sub(dims.logn);
    let scale_t = target_t ^ ((target_t ^ scale_x) & mp31::tbmask(scale_x.wrapping_sub(target_t)));
    let scdiff = scale_x.wrapping_sub(scale_t);

    poly_big_to_fixed(dims.logn, ft_top, rlen, scdiff, rt3);
    poly_big_to_fixed(dims.logn, gt_top, rlen, scdiff, rt4);
    fxp::vect_fft(dims.logn, rt3);
    fxp::vect_fft(dims.logn, rt4);
    fxp::vect_norm_fft(dims.logn, rt1, rt3, rt4);
    fxp::vect_mul2e(rt3, scale_t);
    fxp::vect_mul2e(rt4, scale_t);
    for index in 0..half_degree {
        let denom = rt1.get(index).copied().unwrap_or(Fxr::ZERO);
        let imag_index = index.wrapping_add(half_degree);
        if let Some(slot) = rt3.get_mut(index) {
            *slot = slot.div(denom);
        }
        if let Some(slot) = rt3.get_mut(imag_index) {
            *slot = slot.neg().div(denom);
        }
        if let Some(slot) = rt4.get_mut(index) {
            *slot = slot.div(denom);
        }
        if let Some(slot) = rt4.get_mut(imag_index) {
            *slot = slot.neg().div(denom);
        }
    }
    scale_x
}

/// Converts one plain signed polynomial into RNS+NTT over `slen_adj` primes in place.
fn convert_poly_to_ntt(
    dims: &LevelDims,
    slen_adj: usize,
    poly: &mut [u32],
    gm: &mut [u32],
    scratch: &mut [u32],
) {
    let slen_u32 = cast::truncate_usize_to_u32(dims.slen);
    let layout = StridedLayout::new(dims.slen, dims.degree);
    let total_words = slen_adj.wrapping_mul(dims.degree);
    for prime_index in 0..slen_adj {
        let Some(spec) = mp31::PRIMES.get(prime_index) else { return };
        let rx = mp31::mp_rx31(slen_u32, spec.prime(), spec.p0i(), spec.r2());
        mp31::mp_mkgm(dims.logn, spec, gm);
        let lane_base = prime_index.wrapping_shl(dims.logn);
        let Some(lane) = scratch.get_mut(lane_base..lane_base.wrapping_add(dims.degree)) else {
            return;
        };
        for coeff in 0..dims.degree {
            if let (Some(slot), Some(entry)) = (lane.get_mut(coeff), poly.get(coeff..)) {
                *slot = zint31::zint_mod_small_signed(entry, layout, spec, rx);
            }
        }
        mp31::mp_ntt(dims.logn, lane, gm, spec);
    }
    if let (Some(target), Some(source)) = (poly.get_mut(..total_words), scratch.get(..total_words))
    {
        copy_u32s(target, source);
    }
}

/// Converts `(ft, gt)` in `fgt` into RNS+NTT over `slen_adj = slen + 1` primes in place.
fn convert_fgt_to_ntt(dims: &LevelDims, slen_adj: usize, fgt: &mut [u32], work: &mut [u32]) {
    let Some((ft, gt)) = fgt.split_at_mut_checked(slen_adj.wrapping_mul(dims.degree)) else {
        return;
    };
    let Some((gm, scratch)) = work.split_at_mut_checked(dims.degree) else { return };
    convert_poly_to_ntt(dims, slen_adj, ft, gm, scratch);
    convert_poly_to_ntt(dims, slen_adj, gt, gm, scratch);
}

/// Immutable configuration for one level of Babai reduction.
struct BabaiParams<'key> {
    /// Scale of `(ft, gt)` top window.
    scale_fg: u32,
    /// Bit length of `(ft, gt)` top window.
    scale_x: u32,
    /// Subtraction algorithm for this level.
    mode: SubMode,
    /// Top-level secret polynomial `f` (used at depth 1).
    poly_f: &'key [i8],
    /// Top-level secret polynomial `g` (used at depth 1).
    poly_g: &'key [i8],
}

/// Applies one Babai subtraction step `(Ft, Gt) -= k * (ft, gt) * 2^scale_k`.
fn babai_subtract_step(
    dims: &LevelDims,
    params: &BabaiParams<'_>,
    fg_len: usize,
    scale_k: u32,
    big_ft: &mut [u32],
    big_gt: &mut [u32],
    tail: &mut [u32],
) {
    let slen_adj = match params.mode {
        SubMode::Ntt => dims.slen.wrapping_add(1),
        SubMode::Direct => dims.slen,
    };
    let fgt_size =
        if dims.depth == 1 { 0 } else { slen_adj.wrapping_mul(dims.degree).wrapping_mul(2) };
    let Some((fgt, rest)) = tail.split_at_mut_checked(fgt_size) else { return };
    let Some((factor_k, t2)) = rest.split_at_mut_checked(dims.degree) else { return };

    if dims.depth == 1 {
        let depth1_params = Depth1SubParams {
            logn_top: dims.logn_top,
            fg_len,
            scale_k,
            poly_f: params.poly_f,
            poly_g: params.poly_g,
        };
        poly_sub_kfg_scaled_depth1(&depth1_params, big_ft, big_gt, factor_k, t2);
        return;
    }
    match params.mode {
        SubMode::Ntt => {
            let ntt_params = SubScaledNttParams {
                logn: dims.logn,
                big_len: cast::truncate_usize_to_u32(fg_len),
                small_len: cast::truncate_usize_to_u32(dims.slen),
                scale: scale_k,
            };
            poly_sub_kfg_scaled_ntt(ntt_params, big_ft, big_gt, fgt, factor_k, t2);
        }
        SubMode::Direct => {
            let Some((ft, gt)) = fgt.split_at_checked(slen_adj.wrapping_mul(dims.degree)) else {
                return;
            };
            poly_sub_scaled(dims.logn, big_ft, fg_len, ft, dims.slen, factor_k, scale_k);
            poly_sub_scaled(dims.logn, big_gt, fg_len, gt, dims.slen, factor_k, scale_k);
        }
    }
}

/// Runs Babai reduction rounds on `(Ft, Gt)` at an intermediate NTRU level.
fn run_babai_reduction(
    dims: &LevelDims,
    params: &BabaiParams<'_>,
    work_u32: &mut [u32],
    work_fxr: &mut [Fxr],
) {
    let slen_adj = match params.mode {
        SubMode::Ntt => dims.slen.wrapping_add(1),
        SubMode::Direct => dims.slen,
    };
    let llen_n = dims.llen.wrapping_mul(dims.degree);
    let fgt_size =
        if dims.depth == 1 { 0 } else { slen_adj.wrapping_mul(dims.degree).wrapping_mul(2) };
    let Some((big_ft, rest)) = work_u32.split_at_mut_checked(llen_n) else { return };
    let Some((big_gt, tail)) = rest.split_at_mut_checked(llen_n) else { return };

    let Some((rt3, fx_rest)) = work_fxr.split_at_mut_checked(dims.degree) else { return };
    let Some((rt4, fx_rest)) = fx_rest.split_at_mut_checked(dims.degree) else { return };
    let Some((rt1, fx_rest)) = fx_rest.split_at_mut_checked(dims.degree) else { return };
    let Some(rt2) = fx_rest.get_mut(..dims.degree) else { return };

    if params.mode == SubMode::Ntt
        && let Some((fgt, after_fgt)) = tail.split_at_mut_checked(fgt_size)
        && let Some((_, t2)) = after_fgt.split_at_mut_checked(dims.degree)
    {
        convert_fgt_to_ntt(dims, slen_adj, fgt, t2);
    }

    let mut fg_len = dims.llen;
    let mut scale_big = zint31::LIMB_BITS.wrapping_mul(cast::truncate_usize_to_u32(dims.llen));
    let reduce_bits = REDUCE_BITS
        .get(cast::widen_u32_to_usize(dims.logn_top))
        .copied()
        .unwrap_or(DEFAULT_REDUCE_BITS);

    for _ in 0..MAX_BABAI_ROUNDS {
        let (sch_u32, coff) = divrem31(scale_big);
        let clen = cast::widen_u32_to_usize(sch_u32);
        let start = clen.wrapping_mul(dims.degree);
        let rem_len = fg_len.wrapping_sub(clen);
        if let Some(ft_slice) = big_ft.get(start..) {
            poly_big_to_fixed(dims.logn, ft_slice, rem_len, params.scale_x.wrapping_add(coff), rt1);
        }
        if let Some(gt_slice) = big_gt.get(start..) {
            poly_big_to_fixed(dims.logn, gt_slice, rem_len, params.scale_x.wrapping_add(coff), rt2);
        }
        fxp::vect_fft(dims.logn, rt1);
        fxp::vect_fft(dims.logn, rt2);
        fxp::vect_mul_fft(dims.logn, rt1, rt3);
        fxp::vect_mul_fft(dims.logn, rt2, rt4);
        fxp::vect_add(rt2, rt1);
        fxp::vect_ifft(dims.logn, rt2);
        if let Some(factor_k) = tail.get_mut(fgt_size..fgt_size.wrapping_add(dims.degree)) {
            // reason: `factor_k` and `rt2` both have length `dims.degree`.
            for (slot, &value) in factor_k.iter_mut().zip(rt2.iter()) {
                *slot = value.round().cast_unsigned();
            }
        }
        let scale_k = scale_big.wrapping_sub(params.scale_fg);
        babai_subtract_step(dims, params, fg_len, scale_k, big_ft, big_gt, tail);
        if scale_big <= params.scale_fg {
            break;
        }
        scale_big = if scale_big <= params.scale_fg.wrapping_add(reduce_bits) {
            params.scale_fg
        } else {
            scale_big.wrapping_sub(reduce_bits)
        };
        // Bound: `fg_len` decreases by 1 per pass and is bounded below by `dims.slen`.
        while fg_len > dims.slen
            && zint31::LIMB_BITS
                .wrapping_mul(cast::truncate_usize_to_u32(fg_len.wrapping_sub(dims.slen)))
                > scale_big.wrapping_sub(params.scale_fg).wrapping_add(zint31::LIMB_SIGN_SHIFT)
        {
            fg_len = fg_len.wrapping_sub(1);
        }
    }
}

/// Checks `f*G - g*F = q mod FIRST_PRIME` after intermediate Babai reduction (`depth >= 2`).
fn verify_intermediate_solution(dims: &LevelDims, mode: SubMode, work_u32: &mut [u32]) -> bool {
    let slen_n = dims.slen.wrapping_mul(dims.degree);
    let Some((big_ft, rest)) = work_u32.split_at_mut_checked(slen_n) else { return false };
    let Some((big_gt, rest)) = rest.split_at_mut_checked(slen_n) else { return false };
    let Some((ft, rest)) = rest.split_at_mut_checked(slen_n) else { return false };
    let Some((gt, rest)) = rest.split_at_mut_checked(slen_n) else { return false };
    let Some((t1, rest)) = rest.split_at_mut_checked(slen_n) else { return false };
    let Some((t2, gm)) = rest.split_at_mut_checked(slen_n) else { return false };

    let spec = &mp31::FIRST_PRIME;
    let prime = spec.prime();
    let p0i = spec.p0i();
    let rx = mp31::mp_rx31(cast::truncate_usize_to_u32(dims.slen), prime, p0i, spec.r2());
    mp31::mp_mkgm(dims.logn, spec, gm);
    let layout = StridedLayout::new(dims.slen, dims.degree);
    if mode == SubMode::Direct {
        for coeff in 0..dims.degree {
            let f_val = ft
                .get(coeff..)
                .map(|entry| zint31::zint_mod_small_signed(entry, layout, spec, rx))
                .unwrap_or(0);
            let g_val = gt
                .get(coeff..)
                .map(|entry| zint31::zint_mod_small_signed(entry, layout, spec, rx))
                .unwrap_or(0);
            if let Some(slot) = ft.get_mut(coeff) {
                *slot = f_val;
            }
            if let Some(slot) = gt.get_mut(coeff) {
                *slot = g_val;
            }
        }
        mp31::mp_ntt(dims.logn, ft, gm, spec);
        mp31::mp_ntt(dims.logn, gt, gm, spec);
    }
    for coeff in 0..dims.degree {
        let big_f_val = big_ft
            .get(coeff..)
            .map(|entry| zint31::zint_mod_small_signed(entry, layout, spec, rx))
            .unwrap_or(0);
        let big_g_val = big_gt
            .get(coeff..)
            .map(|entry| zint31::zint_mod_small_signed(entry, layout, spec, rx))
            .unwrap_or(0);
        if let Some(slot) = t1.get_mut(coeff) {
            *slot = big_f_val;
        }
        if let Some(slot) = t2.get_mut(coeff) {
            *slot = big_g_val;
        }
    }
    mp31::mp_ntt(dims.logn, t1, gm, spec);
    mp31::mp_ntt(dims.logn, t2, gm, spec);
    let expected = mp31::mp_mmul(mq::MODULUS_U32, 1, prime, p0i);
    for coeff in 0..dims.degree {
        let f_c = ft.get(coeff).copied().unwrap_or(0);
        let g_c = gt.get(coeff).copied().unwrap_or(0);
        let big_f_c = t1.get(coeff).copied().unwrap_or(0);
        let big_g_c = t2.get(coeff).copied().unwrap_or(0);
        let lhs = mp31::mp_mmul(f_c, big_g_c, prime, p0i);
        let rhs = mp31::mp_mmul(g_c, big_f_c, prime, p0i);
        if mp31::mp_sub(lhs, rhs, prime) != expected {
            return false;
        }
    }
    true
}

/// Solves the NTRU equation at an intermediate recursion level `1 <= depth < logn_top`.
fn solve_ntru_intermediate(
    logn_top: u32,
    poly_f: &[i8],
    poly_g: &[i8],
    depth: u32,
    work_u32: &mut [u32],
    work_fxr: &mut [Fxr],
) -> bool {
    let logn = logn_top.wrapping_sub(depth);
    let degree = 1_usize.wrapping_shl(logn);
    let half_degree = degree >> 1_u32;
    let dims = LevelDims {
        logn_top,
        depth,
        logn,
        degree,
        slen: MOD_SMALL_BL.get(cast::widen_u32_to_usize(depth)).copied().unwrap_or(1),
        llen: MOD_LARGE_BL.get(cast::widen_u32_to_usize(depth)).copied().unwrap_or(1),
        tlen: MOD_SMALL_BL
            .get(cast::widen_u32_to_usize(depth.wrapping_add(1)))
            .copied()
            .unwrap_or(1),
    };

    let min_save = MIN_SAVE_FG.get(cast::widen_u32_to_usize(logn_top)).copied().unwrap_or(0);
    let fg_dest = dims.tlen.wrapping_mul(half_degree).wrapping_mul(2);
    if depth < min_save {
        if let Some(tail) = work_u32.get_mut(fg_dest..) {
            make_fg_intermediate(logn_top, poly_f, poly_g, depth, tail);
        }
    } else {
        let mut save_offset = work_u32.len();
        for saved_depth in min_save..=depth {
            let bl = MOD_SMALL_BL.get(cast::widen_u32_to_usize(saved_depth)).copied().unwrap_or(1);
            let span = bl.wrapping_shl(logn_top.wrapping_add(1).wrapping_sub(saved_depth));
            save_offset = save_offset.wrapping_sub(span);
        }
        move_u32s(work_u32, save_offset, fg_dest, dims.slen.wrapping_mul(degree).wrapping_mul(2));
    }

    lift_intermediate_fg(&dims, work_u32);

    let mode = if depth > 1 && logn >= MIN_LOGN_FGNTT { SubMode::Ntt } else { SubMode::Direct };
    let slen_adj = match mode {
        SubMode::Ntt => dims.slen.wrapping_add(1),
        SubMode::Direct => dims.slen,
    };
    let llen_n = dims.llen.wrapping_mul(degree);
    let slen_n = dims.slen.wrapping_mul(degree);
    if mode == SubMode::Ntt {
        move_u32s(
            work_u32,
            llen_n.wrapping_mul(2).wrapping_add(slen_n),
            llen_n.wrapping_mul(2).wrapping_add(slen_adj.wrapping_mul(degree)),
            slen_n,
        );
    }

    let rlen = WORD_WIN.get(cast::widen_u32_to_usize(depth)).copied().unwrap_or(1);
    let blen = dims.slen.wrapping_sub(rlen);
    let scale_fg = zint31::LIMB_BITS.wrapping_mul(cast::truncate_usize_to_u32(blen));
    let scale_x = prepare_babai_fxr(&dims, slen_adj, blen, rlen, work_u32, work_fxr);
    let babai_params = BabaiParams { scale_fg, scale_x, mode, poly_f, poly_g };
    run_babai_reduction(&dims, &babai_params, work_u32, work_fxr);

    move_u32s(work_u32, llen_n, slen_n, slen_n);
    if depth == 1 {
        return true;
    }
    if mode == SubMode::Ntt {
        move_u32s(work_u32, llen_n.wrapping_mul(2), slen_n.wrapping_mul(2), degree);
        move_u32s(
            work_u32,
            llen_n.wrapping_mul(2).wrapping_add(slen_adj.wrapping_mul(degree)),
            slen_n.wrapping_mul(3),
            degree,
        );
    } else {
        move_u32s(work_u32, llen_n.wrapping_mul(2), slen_n.wrapping_mul(2), slen_n.wrapping_mul(2));
    }
    verify_intermediate_solution(&dims, mode, work_u32)
}

/// Lifts depth-1 `(Fd, Gd)` into top-level unreduced `(Fp, Gp)` in RNS+NTT modulo `FIRST_PRIME`.
fn depth0_lift_fg(logn: u32, poly_f: &[i8], poly_g: &[i8], work_u32: &mut [u32]) {
    let degree = 1_usize.wrapping_shl(logn);
    let half_degree = degree >> 1_u32;
    let spec = &mp31::FIRST_PRIME;
    let prime = spec.prime();
    let p0i = spec.p0i();
    let r2 = spec.r2();

    let Some((fd, after_fd)) = work_u32.split_at_mut_checked(half_degree) else { return };
    let Some((gd, after_gd)) = after_fd.split_at_mut_checked(half_degree) else { return };
    let Some((ft, after_ft)) = after_gd.split_at_mut_checked(degree) else { return };
    let Some((gt, after_gt)) = after_ft.split_at_mut_checked(degree) else { return };
    let Some(gm) = after_gt.get_mut(..degree) else { return };

    mp31::mp_mkgm(logn, spec, gm);
    mp31::poly_mp_set_small(poly_f, prime, ft);
    mp31::poly_mp_set_small(poly_g, prime, gt);
    mp31::mp_ntt(logn, ft, gm, spec);
    mp31::mp_ntt(logn, gt, gm, spec);
    mp31::poly_mp_set(fd, prime);
    mp31::poly_mp_set(gd, prime);
    mp31::mp_ntt(logn.wrapping_sub(1), fd, gm, spec);
    mp31::mp_ntt(logn.wrapping_sub(1), gd, gm, spec);
    for index in 0..half_degree {
        let pair = index.wrapping_shl(1);
        let fa = ft.get(pair).copied().unwrap_or(0);
        let fb = ft.get(pair.wrapping_add(1)).copied().unwrap_or(0);
        let ga = gt.get(pair).copied().unwrap_or(0);
        let gb = gt.get(pair.wrapping_add(1)).copied().unwrap_or(0);
        let mfd = mp31::mp_mmul(fd.get(index).copied().unwrap_or(0), r2, prime, p0i);
        let mgd = mp31::mp_mmul(gd.get(index).copied().unwrap_or(0), r2, prime, p0i);
        if let Some(slot) = ft.get_mut(pair) {
            *slot = mp31::mp_mmul(gb, mfd, prime, p0i);
        }
        if let Some(slot) = ft.get_mut(pair.wrapping_add(1)) {
            *slot = mp31::mp_mmul(ga, mfd, prime, p0i);
        }
        if let Some(slot) = gt.get_mut(pair) {
            *slot = mp31::mp_mmul(fb, mgd, prime, p0i);
        }
        if let Some(slot) = gt.get_mut(pair.wrapping_add(1)) {
            *slot = mp31::mp_mmul(fa, mgd, prime, p0i);
        }
    }
}

/// Computes the top-level Gram numerator `t1` and denominator `t2` modulo `FIRST_PRIME`.
fn depth0_compute_gram(logn: u32, poly_f: &[i8], poly_g: &[i8], work_u32: &mut [u32]) {
    let degree = 1_usize.wrapping_shl(logn);
    let spec = &mp31::FIRST_PRIME;
    let prime = spec.prime();
    let p0i = spec.p0i();
    let r2 = spec.r2();

    let Some((big_fp, rest)) = work_u32.split_at_mut_checked(degree) else { return };
    let Some((big_gp, rest)) = rest.split_at_mut_checked(degree) else { return };
    let Some((t1, rest)) = rest.split_at_mut_checked(degree) else { return };
    let Some((t2, rest)) = rest.split_at_mut_checked(degree) else { return };
    let Some((t3, rest)) = rest.split_at_mut_checked(degree) else { return };
    let Some(t4) = rest.get_mut(..degree) else { return };

    mp31::poly_mp_set_small(poly_f, prime, t4);
    mp31::mp_ntt(logn, t4, t2, spec);
    for index in 0..degree {
        let adj = mp31::mp_mmul(
            t4.get(degree.wrapping_sub(1).wrapping_sub(index)).copied().unwrap_or(0),
            r2,
            prime,
            p0i,
        );
        if let Some(slot) = t1.get_mut(index) {
            *slot = mp31::mp_mmul(adj, big_fp.get(index).copied().unwrap_or(0), prime, p0i);
        }
        if let Some(slot) = t3.get_mut(index) {
            *slot = mp31::mp_mmul(adj, t4.get(index).copied().unwrap_or(0), prime, p0i);
        }
    }
    mp31::poly_mp_set_small(poly_g, prime, t4);
    mp31::mp_ntt(logn, t4, t2, spec);
    for index in 0..degree {
        let adj = mp31::mp_mmul(
            t4.get(degree.wrapping_sub(1).wrapping_sub(index)).copied().unwrap_or(0),
            r2,
            prime,
            p0i,
        );
        if let Some(slot) = t1.get_mut(index) {
            *slot = mp31::mp_add(
                *slot,
                mp31::mp_mmul(adj, big_gp.get(index).copied().unwrap_or(0), prime, p0i),
                prime,
            );
        }
        if let Some(slot) = t3.get_mut(index) {
            *slot = mp31::mp_add(
                *slot,
                mp31::mp_mmul(adj, t4.get(index).copied().unwrap_or(0), prime, p0i),
                prime,
            );
        }
    }
    mp31::mp_igm_from_gm(logn, prime, t2, t4);
    mp31::mp_intt(logn, t1, t4, spec);
    mp31::mp_intt(logn, t3, t4, spec);
    for index in 0..degree {
        if let Some(slot) = t1.get_mut(index) {
            *slot = mp31::mp_norm(*slot, prime).cast_unsigned();
        }
        if let Some(slot) = t2.get_mut(index) {
            *slot = mp31::mp_norm(t3.get(index).copied().unwrap_or(0), prime).cast_unsigned();
        }
    }
}

/// Divides `t1` by `t2` in fixed-point FFT and stores rounded `k mod FIRST_PRIME` in `t1`.
fn depth0_fft_quotient(logn: u32, work_u32: &mut [u32], work_fxr: &mut [Fxr]) -> bool {
    let degree = 1_usize.wrapping_shl(logn);
    let half_degree = degree >> 1_u32;
    let prime = mp31::FIRST_PRIME.prime();
    let Some(after_fg) = work_u32.get_mut(degree.wrapping_mul(2)..) else { return false };
    let Some((t1, t2)) = after_fg.split_at_mut_checked(degree) else { return false };
    let Some((rt2, rt3)) = work_fxr.split_at_mut_checked(half_degree) else { return false };
    let Some(rt3) = rt3.get_mut(..degree) else { return false };

    // reason: `rt3` and `t2[..degree]` both have length `degree`.
    for (slot, &word) in rt3.iter_mut().zip(t2.iter()) {
        let scaled = i64::from(word.cast_signed()).wrapping_shl(DEPTH0_FXR_SHIFT);
        *slot = Fxr::from_scaled32(scaled.cast_unsigned());
    }
    fxp::vect_fft(logn, rt3);
    // reason: `rt2` and `rt3[..half_degree]` both have length `half_degree`.
    for (slot, &value) in rt2.iter_mut().zip(rt3.iter()) {
        *slot = value;
    }
    // reason: `rt3` and `t1` both have length `degree`.
    for (slot, &word) in rt3.iter_mut().zip(t1.iter()) {
        let scaled = i64::from(word.cast_signed()).wrapping_shl(DEPTH0_FXR_SHIFT);
        *slot = Fxr::from_scaled32(scaled.cast_unsigned());
    }
    fxp::vect_fft(logn, rt3);
    fxp::vect_div_selfadj_fft(logn, rt3, rt2);
    fxp::vect_ifft(logn, rt3);
    // reason: `t1` and `rt3` both have length `degree`.
    for (slot, &value) in t1.iter_mut().zip(rt3.iter()) {
        *slot = mp31::mp_set(value.round(), prime);
    }
    true
}

/// Solves the NTRU equation at top level (`depth = 0`), leaving signed `(F, G)` in `work_u32[0..2*N]`.
fn solve_ntru_depth0(
    logn: u32,
    poly_f: &[i8],
    poly_g: &[i8],
    work_u32: &mut [u32],
    work_fxr: &mut [Fxr],
) -> bool {
    let degree = 1_usize.wrapping_shl(logn);
    let spec = &mp31::FIRST_PRIME;
    let prime = spec.prime();
    let p0i = spec.p0i();
    let r2 = spec.r2();

    depth0_lift_fg(logn, poly_f, poly_g, work_u32);
    move_u32s(work_u32, degree, 0, degree.wrapping_mul(2));
    depth0_compute_gram(logn, poly_f, poly_g, work_u32);
    if !depth0_fft_quotient(logn, work_u32, work_fxr) {
        return false;
    }

    let Some((big_fp, rest)) = work_u32.split_at_mut_checked(degree) else { return false };
    let Some((big_gp, rest)) = rest.split_at_mut_checked(degree) else { return false };
    let Some((t1, rest)) = rest.split_at_mut_checked(degree) else { return false };
    let Some((t2, rest)) = rest.split_at_mut_checked(degree) else { return false };
    let Some((t3, rest)) = rest.split_at_mut_checked(degree) else { return false };
    let Some(t4) = rest.get_mut(..degree) else { return false };

    mp31::mp_mkgm(logn, spec, t4);
    mp31::mp_ntt(logn, t1, t4, spec);
    mp31::poly_mp_set_small(poly_f, prime, t2);
    mp31::poly_mp_set_small(poly_g, prime, t3);
    mp31::mp_ntt(logn, t2, t4, spec);
    mp31::mp_ntt(logn, t3, t4, spec);
    let expected = mp31::mp_mmul(mq::MODULUS_U32, 1, prime, p0i);
    for index in 0..degree {
        let kv = mp31::mp_mmul(t1.get(index).copied().unwrap_or(0), r2, prime, p0i);
        let f_val = t2.get(index).copied().unwrap_or(0);
        let g_val = t3.get(index).copied().unwrap_or(0);
        let fp_new = mp31::mp_sub(
            big_fp.get(index).copied().unwrap_or(0),
            mp31::mp_mmul(kv, f_val, prime, p0i),
            prime,
        );
        let gp_new = mp31::mp_sub(
            big_gp.get(index).copied().unwrap_or(0),
            mp31::mp_mmul(kv, g_val, prime, p0i),
            prime,
        );
        if let Some(slot) = big_fp.get_mut(index) {
            *slot = fp_new;
        }
        if let Some(slot) = big_gp.get_mut(index) {
            *slot = gp_new;
        }
        let check = mp31::mp_sub(
            mp31::mp_mmul(f_val, gp_new, prime, p0i),
            mp31::mp_mmul(g_val, fp_new, prime, p0i),
            prime,
        );
        if check != expected {
            return false;
        }
    }
    mp31::mp_igm_from_gm(logn, prime, t4, t1);
    mp31::mp_intt(logn, big_fp, t1, spec);
    mp31::mp_intt(logn, big_gp, t1, spec);
    mp31::poly_mp_norm(big_fp, prime);
    mp31::poly_mp_norm(big_gp, prime);
    true
}

/// Solves `f*G - g*F = q mod X^n + 1` with `|F_i|, |G_i| <= 127` for `1 <= logn <= 10`.
pub(crate) fn solve(
    logn: u32,
    poly_f: &[i8],
    poly_g: &[i8],
    poly_cap_f: &mut [i8],
    poly_cap_g: &mut [i8],
    work_u32: &mut [u32],
    work_fxr: &mut [Fxr],
) -> bool {
    let degree = 1_usize.wrapping_shl(logn);
    if !solve_ntru_deepest(logn, poly_f, poly_g, work_u32) {
        return false;
    }
    for depth in (1..logn).rev() {
        if !solve_ntru_intermediate(logn, poly_f, poly_g, depth, work_u32, work_fxr) {
            return false;
        }
    }
    if !solve_ntru_depth0(logn, poly_f, poly_g, work_u32, work_fxr) {
        return false;
    }
    let Some(solution) = work_u32.get(..degree.wrapping_mul(2)) else { return false };
    for &word in solution {
        let signed = word.cast_signed();
        if !(-MAX_SMALL_COEFF..=MAX_SMALL_COEFF).contains(&signed) {
            return false;
        }
    }
    let Some((sol_f, sol_g)) = solution.split_at_checked(degree) else { return false };
    // reason: `poly_cap_f` and `sol_f` both have length `degree`.
    for (slot, &word) in poly_cap_f.iter_mut().zip(sol_f) {
        *slot = cast::truncate_u32_to_i8(word);
    }
    // reason: `poly_cap_g` and `sol_g` both have length `degree`.
    for (slot, &word) in poly_cap_g.iter_mut().zip(sol_g) {
        *slot = cast::truncate_u32_to_i8(word);
    }
    true
}
