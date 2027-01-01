//! Polynomials in `R_q = Z_q[X] / (X^256 + 1)` for ML-DSA-65: 4-pass 2-layer fused radix-4
//! forward and inverse NTT, pointwise Montgomery arithmetic, and constant-time norm checks.

#[cfg(not(target_pointer_width = "64"))]
use core::mem;

use zeroize::Zeroize;

use crate::mldsa::field;
use crate::wipe;

/// Coefficients per 4-element radix-4 group at the unit stride (`quarter = 1`).
const RADIX4_GROUP: usize = 4;

/// Coefficients per quarter in the final inverse NTT pass (`N / 4 = 64`).
const FINAL_QUARTER: usize = field::N / RADIX4_GROUP;

/// A 256-coefficient polynomial modulo `q = 8_380_417`.
///
/// May hold secret coefficients; callers wipe it through [`Zeroize`].
#[repr(C)]
pub(crate) struct Poly {
    /// Coefficients in degree order (or bit-reversed NTT order in the transform domain).
    coefficients: [i32; field::N],
}

const _: () = assert!(
    size_of::<Poly>() == field::N * size_of::<i32>() && align_of::<Poly>() == align_of::<i32>(),
    "Poly is a flat array of 256 i32 coefficients with no padding"
);

impl Poly {
    /// The zero polynomial.
    pub(crate) const ZERO: Self = Self { coefficients: [0_i32; field::N] };

    /// Borrows the 256 coefficients.
    pub(crate) const fn coefficients(&self) -> &[i32; field::N] {
        &self.coefficients
    }

    /// Returns a nonzero mask iff any centered coefficient has `|center_mod(c)| >= bound`,
    /// scanning all 256 coefficients without data-dependent branches.
    pub(crate) fn exceeds_norm_mask(&self, bound: i32) -> u32 {
        let mut rejected: u32 = 0;
        for &coeff in &self.coefficients {
            rejected |= field::centered_exceeds_norm_mask(field::center_mod(coeff), bound);
        }
        rejected
    }

    /// Returns a nonzero mask iff any coefficient has `|LowBits(c)| >= bound`, scanning all 256
    /// coefficients without data-dependent branches.
    pub(crate) fn low_bits_exceeds_norm_mask(&self, bound: i32) -> u32 {
        let mut rejected: u32 = 0;
        for &coeff in &self.coefficients {
            rejected |= field::centered_exceeds_norm_mask(field::low_bits(coeff), bound);
        }
        rejected
    }

    /// Borrows the 256 coefficients mutably.
    pub(crate) const fn coefficients_mut(&mut self) -> &mut [i32; field::N] {
        &mut self.coefficients
    }

    /// Sets every coefficient to zero.
    pub(crate) fn clear(&mut self) {
        self.coefficients.fill(0_i32);
    }

    /// Partially reduces every coefficient into `(-q, q)`.
    pub(crate) fn reduce32(&mut self) {
        for coeff in &mut self.coefficients {
            *coeff = field::reduce32(*coeff);
        }
    }

    /// Applies the forward number-theoretic transform (FIPS 204 Algorithm 41) via four 2-layer
    /// fused radix-4 passes (half the memory passes of 8 radix-2 layers) with lazy reduction.
    ///
    /// For inputs with `|c| < q`, outputs stay strictly below `9q` in magnitude.
    // reason: barrier keeping the 1,024-byte polynomial NTT out of line so keygen, sign, and
    // verify share one copy.
    #[inline(never)]
    pub(crate) fn ntt(&mut self) {
        forward_radix4_pass::<64>(&mut self.coefficients, &field::ZETAS[1..2], &field::ZETAS[2..4]);
        forward_radix4_pass::<16>(
            &mut self.coefficients,
            &field::ZETAS[4..8],
            &field::ZETAS[8..16],
        );
        forward_radix4_pass::<4>(
            &mut self.coefficients,
            &field::ZETAS[16..32],
            &field::ZETAS[32..64],
        );
        forward_radix4_unit(
            &mut self.coefficients,
            &field::ZETAS[64..128],
            &field::ZETAS[128..256],
        );
    }

    /// Applies the inverse number-theoretic transform (FIPS 204 Algorithm 42) via four 2-layer
    /// fused radix-4 passes, fusing `256^-1 * R^2 mod q` into the final pass so the output exits
    /// the Montgomery domain after one pointwise multiplication without a `to_mont` pass.
    ///
    /// For inputs with `|c| < 6q`, outputs lie strictly in `(-q, q)`.
    // reason: barrier keeping the 1,024-byte polynomial inverse NTT out of line so keygen, sign,
    // and verify share one copy.
    #[inline(never)]
    pub(crate) fn inverse_ntt(&mut self) {
        inverse_radix4_unit(
            &mut self.coefficients,
            &field::ZETAS[128..256],
            &field::ZETAS[64..128],
        );
        inverse_radix4_pass::<4>(
            &mut self.coefficients,
            &field::ZETAS[32..64],
            &field::ZETAS[16..32],
        );
        inverse_radix4_pass::<16>(
            &mut self.coefficients,
            &field::ZETAS[8..16],
            &field::ZETAS[4..8],
        );
        inverse_final_radix4_pass(&mut self.coefficients);
    }

    /// Replaces `self[i]` with `montgomery_multiply(other[i], self[i])` for all 256 coefficients.
    pub(crate) fn pointwise_mont_mul_assign(&mut self, other: &Self) {
        // reason: both polynomials hold `N = 256` coefficients by their type.
        for (slot, &factor) in self.coefficients.iter_mut().zip(&other.coefficients) {
            *slot = field::montgomery_multiply(factor, *slot);
        }
    }

    /// Replaces `self[i]` with `-montgomery_multiply(other[i], self[i])` for all 256 coefficients.
    pub(crate) fn pointwise_mont_neg_mul_assign(&mut self, other: &Self) {
        // reason: both polynomials hold `N = 256` coefficients by their type.
        for (slot, &factor) in self.coefficients.iter_mut().zip(&other.coefficients) {
            // reason: `montgomery_multiply` returns a value in `(-q, q)`, so negation never wraps.
            *slot = field::montgomery_multiply(factor, *slot).wrapping_neg();
        }
    }

    /// Subtracts `other` from `self` and partially reduces each coefficient into `(-q, q)`.
    pub(crate) fn sub_reduce_assign(&mut self, other: &Self) {
        // reason: both polynomials hold `N` coefficients by their type.
        for (slot, &subtrahend) in self.coefficients.iter_mut().zip(&other.coefficients) {
            // reason: both operands are in `(-q, q)`, so their difference is within `(-2q, 2q)`.
            *slot = field::reduce32(slot.wrapping_sub(subtrahend));
        }
    }
}

impl Zeroize for Poly {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn zeroize(&mut self) {
        wipe::i32s(&mut self.coefficients);
    }
}

/// Applies two fused forward NTT layers (`2 * QUARTER` then `QUARTER`) in one pass over
/// `coefficients` for `QUARTER` in `{64, 16, 4}` using fixed-size chunks for 64-bit SIMD.
#[cfg(target_pointer_width = "64")]
fn forward_radix4_pass<const QUARTER: usize>(
    coefficients: &mut [i32; field::N],
    zetas_first: &[i32],
    zetas_second: &[i32],
) {
    let (quarters, _) = coefficients.as_chunks_mut::<QUARTER>();
    let (blocks, _) = quarters.as_chunks_mut::<RADIX4_GROUP>();
    let (second_pairs, _) = zetas_second.as_chunks::<2>();
    // reason: `N / (4 * QUARTER)` blocks of 4 quarters match `zetas_first` and `second_pairs`.
    for (([q0, q1, q2, q3], &z0), &[z1, z2]) in blocks.iter_mut().zip(zetas_first).zip(second_pairs)
    {
        // reason: all four quarters hold `QUARTER` coefficients by their type.
        for (((c0, c1), c2), c3) in q0.iter_mut().zip(q1).zip(q2).zip(q3) {
            let t0 = field::montgomery_multiply(z0, *c2);
            let t1 = field::montgomery_multiply(z0, *c3);
            // reason: input magnitude `< q` grows by `< q` per layer, staying `< 9q << 2^31`.
            let b0 = c0.wrapping_add(t0);
            let b2 = c0.wrapping_sub(t0);
            let b1 = c1.wrapping_add(t1);
            let b3 = c1.wrapping_sub(t1);
            let u0 = field::montgomery_multiply(z1, b1);
            let u1 = field::montgomery_multiply(z2, b3);
            *c0 = b0.wrapping_add(u0);
            *c1 = b0.wrapping_sub(u0);
            *c2 = b2.wrapping_add(u1);
            *c3 = b2.wrapping_sub(u1);
        }
    }
}

/// Dispatches a forward radix-4 pass to one shared out-of-line loop on 32-bit targets.
#[cfg(not(target_pointer_width = "64"))]
fn forward_radix4_pass<const QUARTER: usize>(
    coefficients: &mut [i32; field::N],
    zetas_first: &[i32],
    zetas_second: &[i32],
) {
    forward_radix4_pass_compact(coefficients, QUARTER, zetas_first, zetas_second);
}

/// Applies two fused forward NTT layers (`2 * quarter` then `quarter`) in one pass over
/// `coefficients` for `quarter` in `{64, 16, 4}`.
#[cfg(not(target_pointer_width = "64"))]
// reason: barrier keeping the radix-4 forward butterfly loop out of line across 3 passes on
// 32-bit targets.
#[inline(never)]
fn forward_radix4_pass_compact(
    coefficients: &mut [i32; field::N],
    quarter: usize,
    zetas_first: &[i32],
    zetas_second: &[i32],
) {
    let mut rest: &mut [i32] = coefficients;
    let mut first_iter = zetas_first.iter();
    let mut second_iter = zetas_second.iter();
    // Bound: each iteration consumes `4 * quarter` elements (`N / (4 * quarter)` iterations).
    while let Some((q0, after0)) = mem::take(&mut rest).split_at_mut_checked(quarter)
        && let Some((q1, after1)) = after0.split_at_mut_checked(quarter)
        && let Some((q2, after2)) = after1.split_at_mut_checked(quarter)
        && let Some((q3, later)) = after2.split_at_mut_checked(quarter)
        && let Some(&z0) = first_iter.next()
        && let Some(&z1) = second_iter.next()
        && let Some(&z2) = second_iter.next()
    {
        // reason: all four quarters were split to `quarter` elements above.
        for (((c0, c1), c2), c3) in q0.iter_mut().zip(q1).zip(q2).zip(q3) {
            let t0 = field::montgomery_multiply(z0, *c2);
            let t1 = field::montgomery_multiply(z0, *c3);
            // reason: input magnitude `< q` grows by `< q` per layer, staying `< 9q << 2^31`.
            let b0 = c0.wrapping_add(t0);
            let b2 = c0.wrapping_sub(t0);
            let b1 = c1.wrapping_add(t1);
            let b3 = c1.wrapping_sub(t1);
            let u0 = field::montgomery_multiply(z1, b1);
            let u1 = field::montgomery_multiply(z2, b3);
            *c0 = b0.wrapping_add(u0);
            *c1 = b0.wrapping_sub(u0);
            *c2 = b2.wrapping_add(u1);
            *c3 = b2.wrapping_sub(u1);
        }
        rest = later;
    }
}

/// Applies the final two fused forward NTT layers (`len = 2` then `len = 1`) over 64 groups of 4.
fn forward_radix4_unit(
    coefficients: &mut [i32; field::N],
    zetas_first: &[i32],
    zetas_second: &[i32],
) {
    let (groups, _) = coefficients.as_chunks_mut::<RADIX4_GROUP>();
    let (second_pairs, _) = zetas_second.as_chunks::<2>();
    // reason: 64 groups of 4 coefficients match 64 outer twiddles and 64 pairs of inner twiddles.
    for (([c0, c1, c2, c3], &z0), &[z1, z2]) in groups.iter_mut().zip(zetas_first).zip(second_pairs)
    {
        let t0 = field::montgomery_multiply(z0, *c2);
        let t1 = field::montgomery_multiply(z0, *c3);
        // reason: after 6 layers magnitude is `< 7q`, so adding/subtracting `< q` stays `< 9q`.
        let b0 = c0.wrapping_add(t0);
        let b2 = c0.wrapping_sub(t0);
        let b1 = c1.wrapping_add(t1);
        let b3 = c1.wrapping_sub(t1);
        let u0 = field::montgomery_multiply(z1, b1);
        let u1 = field::montgomery_multiply(z2, b3);
        *c0 = b0.wrapping_add(u0);
        *c1 = b0.wrapping_sub(u0);
        *c2 = b2.wrapping_add(u1);
        *c3 = b2.wrapping_sub(u1);
    }
}

/// Applies the first two fused inverse NTT layers (`len = 1` then `len = 2`) over 64 groups of 4.
fn inverse_radix4_unit(
    coefficients: &mut [i32; field::N],
    zetas_inner: &[i32],
    zetas_outer: &[i32],
) {
    let (groups, _) = coefficients.as_chunks_mut::<RADIX4_GROUP>();
    let (inner_pairs, _) = zetas_inner.as_chunks::<2>();
    // reason: 64 groups of 4 coefficients match 64 reversed inner pairs and 64 reversed outer
    // twiddles. Note each pair `[lo, hi]` is consumed high-index first (`z1 = hi`, `z2 = lo`).
    for (([c0, c1, c2, c3], &[z2, z1]), &z0) in
        groups.iter_mut().zip(inner_pairs.iter().rev()).zip(zetas_outer.iter().rev())
    {
        // reason: inputs enter `< 6q`, so `t0 +/- t2` stays `< 24q << 2^31`; `reduce32` brings
        // `c0` to `< q` while `c1 < 2q` and `c2, c3 < q`, so every output exits `< 2q`.
        let t0 = c0.wrapping_add(*c1);
        let t1 = field::montgomery_multiply(z1, c1.wrapping_sub(*c0));
        let t2 = c2.wrapping_add(*c3);
        let t3 = field::montgomery_multiply(z2, c3.wrapping_sub(*c2));
        *c0 = field::reduce32(t0.wrapping_add(t2));
        *c1 = t1.wrapping_add(t3);
        *c2 = field::montgomery_multiply(z0, t2.wrapping_sub(t0));
        *c3 = field::montgomery_multiply(z0, t3.wrapping_sub(t1));
    }
}

/// Applies two fused inverse NTT layers (`QUARTER` then `2 * QUARTER`) in one pass over
/// `coefficients` for `QUARTER` in `{4, 16}` without intermediate `reduce32` using fixed-size
/// chunks for 64-bit SIMD.
#[cfg(target_pointer_width = "64")]
fn inverse_radix4_pass<const QUARTER: usize>(
    coefficients: &mut [i32; field::N],
    zetas_inner: &[i32],
    zetas_outer: &[i32],
) {
    let (quarters, _) = coefficients.as_chunks_mut::<QUARTER>();
    let (blocks, _) = quarters.as_chunks_mut::<RADIX4_GROUP>();
    let (inner_pairs, _) = zetas_inner.as_chunks::<2>();
    // reason: `N / (4 * QUARTER)` blocks of 4 quarters match reversed `inner_pairs` and
    // `zetas_outer`; each pair `[lo, hi]` is consumed high-index first (`z1 = hi`, `z2 = lo`).
    for (([q0, q1, q2, q3], &[z2, z1]), &z0) in
        blocks.iter_mut().zip(inner_pairs.iter().rev()).zip(zetas_outer.iter().rev())
    {
        // reason: all four quarters hold `QUARTER` coefficients by their type.
        for (((c0, c1), c2), c3) in q0.iter_mut().zip(q1).zip(q2).zip(q3) {
            // reason: pass 2 (`QUARTER = 4`) enters `< 2q` and exits `< 8q`; pass 3
            // (`QUARTER = 16`) enters `< 8q` and exits `< 32q << 2^31`.
            let t0 = c0.wrapping_add(*c1);
            let t1 = field::montgomery_multiply(z1, c1.wrapping_sub(*c0));
            let t2 = c2.wrapping_add(*c3);
            let t3 = field::montgomery_multiply(z2, c3.wrapping_sub(*c2));
            *c0 = t0.wrapping_add(t2);
            *c1 = t1.wrapping_add(t3);
            *c2 = field::montgomery_multiply(z0, t2.wrapping_sub(t0));
            *c3 = field::montgomery_multiply(z0, t3.wrapping_sub(t1));
        }
    }
}

/// Dispatches an inverse radix-4 pass to one shared out-of-line loop on 32-bit targets.
#[cfg(not(target_pointer_width = "64"))]
fn inverse_radix4_pass<const QUARTER: usize>(
    coefficients: &mut [i32; field::N],
    zetas_inner: &[i32],
    zetas_outer: &[i32],
) {
    inverse_radix4_pass_compact(coefficients, QUARTER, zetas_inner, zetas_outer);
}

/// Applies two fused inverse NTT layers (`quarter` then `2 * quarter`) in one pass over
/// `coefficients` for `quarter` in `{4, 16}` without intermediate `reduce32`.
#[cfg(not(target_pointer_width = "64"))]
// reason: barrier keeping the radix-4 inverse butterfly loop out of line across 2 passes on
// 32-bit targets.
#[inline(never)]
fn inverse_radix4_pass_compact(
    coefficients: &mut [i32; field::N],
    quarter: usize,
    zetas_inner: &[i32],
    zetas_outer: &[i32],
) {
    let mut rest: &mut [i32] = coefficients;
    let mut inner_iter = zetas_inner.iter().rev();
    let mut outer_iter = zetas_outer.iter().rev();
    // Bound: each iteration consumes `4 * quarter` elements (`N / (4 * quarter)` iterations).
    while let Some((q0, after0)) = mem::take(&mut rest).split_at_mut_checked(quarter)
        && let Some((q1, after1)) = after0.split_at_mut_checked(quarter)
        && let Some((q2, after2)) = after1.split_at_mut_checked(quarter)
        && let Some((q3, later)) = after2.split_at_mut_checked(quarter)
        && let Some(&z1) = inner_iter.next()
        && let Some(&z2) = inner_iter.next()
        && let Some(&z0) = outer_iter.next()
    {
        // reason: all four quarters were split to `quarter` elements above.
        for (((c0, c1), c2), c3) in q0.iter_mut().zip(q1).zip(q2).zip(q3) {
            // reason: pass 2 (`quarter = 4`) enters `< 2q` and exits `< 8q`; pass 3
            // (`quarter = 16`) enters `< 8q` and exits `< 32q << 2^31`.
            let t0 = c0.wrapping_add(*c1);
            let t1 = field::montgomery_multiply(z1, c1.wrapping_sub(*c0));
            let t2 = c2.wrapping_add(*c3);
            let t3 = field::montgomery_multiply(z2, c3.wrapping_sub(*c2));
            *c0 = t0.wrapping_add(t2);
            *c1 = t1.wrapping_add(t3);
            *c2 = field::montgomery_multiply(z0, t2.wrapping_sub(t0));
            *c3 = field::montgomery_multiply(z0, t3.wrapping_sub(t1));
        }
        rest = later;
    }
}

/// Applies the final two inverse NTT layers (`len = 64` then `len = 128`) fused with
/// `F_MONT_R = 256^-1 * R^2 mod q` so all outputs land strictly in `(-q, q)`.
fn inverse_final_radix4_pass(coefficients: &mut [i32; field::N]) {
    let ([q0, q1, q2, q3], _) = coefficients.as_chunks_mut::<FINAL_QUARTER>() else { return };
    let z1 = field::ZETAS[3];
    let z2 = field::ZETAS[2];
    // reason: all four quarters hold `N / 4 = 64` coefficients by their type.
    for (((c0, c1), c2), c3) in q0.iter_mut().zip(q1).zip(q2).zip(q3) {
        // reason: pass 3 outputs `< 32q`, so `t0 +/- t2` stays `< 128q < 2^30` and every
        // Montgomery product stays `< 2^29 * q` (4x below `2^31 * q`).
        let t0 = c0.wrapping_add(*c1);
        let t1 = field::montgomery_multiply(z1, c1.wrapping_sub(*c0));
        let t2 = c2.wrapping_add(*c3);
        let t3 = field::montgomery_multiply(z2, c3.wrapping_sub(*c2));
        *c0 = field::montgomery_multiply(field::F_MONT_R, t0.wrapping_add(t2));
        *c1 = field::montgomery_multiply(field::F_MONT_R, t1.wrapping_add(t3));
        *c2 = field::montgomery_multiply(field::FINAL_INVERSE_ZETA, t2.wrapping_sub(t0));
        *c3 = field::montgomery_multiply(field::FINAL_INVERSE_ZETA, t3.wrapping_sub(t1));
    }
}
