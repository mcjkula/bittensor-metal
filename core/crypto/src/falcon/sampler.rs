//! Constant-time discrete Gaussian sampler (`SamplerZ`) and iterative `ffSampling` for Falcon
//! signing.

use core::fmt;

use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::cast;
use crate::falcon::fft;
use crate::falcon::fpr::{self, Fpr};
use crate::falcon::prng::ShakePrng;

/// `1 / (2 * 1.8205^2)` used by bimodal Gaussian rejection sampling.
const INV_2SQRSIGMA0: Fpr = Fpr::scaled(5_435_486_223_186_882, -55);

/// `ln(2)` as an exact IEEE-754 binary64 constant.
const LOG2: Fpr = Fpr::scaled(6_243_314_768_165_359, -53);

/// `1 / ln(2)` as an exact IEEE-754 binary64 constant.
const INV_LOG2: Fpr = Fpr::scaled(6_497_320_848_556_798, -52);

/// Inverse standard deviation `1 / sigma` for Falcon-512 (`logn = 9`).
const INV_SIGMA_512: Fpr = Fpr::scaled(6_956_347_512_113_097, -60);

/// Inverse standard deviation `1 / sigma` for Falcon-1024 (`logn = 10`).
const INV_SIGMA_1024: Fpr = Fpr::scaled(6_846_791_885_593_314, -60);

/// Minimum standard deviation `sigma_min` for Falcon-512 (`logn = 9`).
const SIGMA_MIN_512: Fpr = Fpr::scaled(5_754_851_361_258_101, -52);

/// Minimum standard deviation `sigma_min` for Falcon-1024 (`logn = 10`).
const SIGMA_MIN_1024: Fpr = Fpr::scaled(5_846_934_829_975_396, -52);

/// Packs three 24-bit base-`2^24` RCDT limbs into one 72-bit `u128` threshold.
#[cfg(target_pointer_width = "64")]
const fn rcdt_u128(hi: u128, mid: u128, lo: u128) -> u128 {
    (hi << 48_u32) | (mid << 24_u32) | lo
}

/// 18-entry reverse cumulative distribution table (RCDT) packed as 72-bit `u128` thresholds on
/// 64-bit targets.
#[cfg(target_pointer_width = "64")]
static GAUSS0_RCDT: [u128; 18] = [
    rcdt_u128(10_745_844, 3_068_844, 3_741_698),
    rcdt_u128(5_559_083, 1_580_863, 8_248_194),
    rcdt_u128(2_260_429, 13_669_192, 2_736_639),
    rcdt_u128(708_981, 4_421_575, 10_046_180),
    rcdt_u128(169_348, 7_122_675, 4_136_815),
    rcdt_u128(30_538, 13_063_405, 7_650_655),
    rcdt_u128(4_132, 14_505_003, 7_826_148),
    rcdt_u128(417, 16_768_101, 11_363_290),
    rcdt_u128(31, 8_444_042, 8_086_568),
    rcdt_u128(1, 12_844_466, 265_321),
    rcdt_u128(0, 1_232_676, 13_644_283),
    rcdt_u128(0, 38_047, 9_111_839),
    rcdt_u128(0, 870, 6_138_264),
    rcdt_u128(0, 14, 12_545_723),
    rcdt_u128(0, 0, 3_104_126),
    rcdt_u128(0, 0, 28_824),
    rcdt_u128(0, 0, 198),
    rcdt_u128(0, 0, 1),
];

/// 18-entry reverse cumulative distribution table (RCDT) in base `2^24` for `gaussian0` on 32-bit
/// targets.
#[cfg(not(target_pointer_width = "64"))]
static GAUSS0_RCDT: [[u32; 3]; 18] = [
    [10_745_844, 3_068_844, 3_741_698],
    [5_559_083, 1_580_863, 8_248_194],
    [2_260_429, 13_669_192, 2_736_639],
    [708_981, 4_421_575, 10_046_180],
    [169_348, 7_122_675, 4_136_815],
    [30_538, 13_063_405, 7_650_655],
    [4_132, 14_505_003, 7_826_148],
    [417, 16_768_101, 11_363_290],
    [31, 8_444_042, 8_086_568],
    [1, 12_844_466, 265_321],
    [0, 1_232_676, 13_644_283],
    [0, 38_047, 9_111_839],
    [0, 870, 6_138_264],
    [0, 14, 12_545_723],
    [0, 0, 3_104_126],
    [0, 0, 28_824],
    [0, 0, 198],
    [0, 0, 1],
];

/// 24-bit limb mask for `gaussian0` on 32-bit targets.
#[cfg(not(target_pointer_width = "64"))]
const LIMB_24_MASK: u32 = 0x00FF_FFFF;

/// Logarithmic degree for Falcon-512 (`2^9 = 512`).
const LOGN_512: u32 = 9;

/// Bytes compared in [`Sampler::ber_exp`].
const BER_EXP_BYTES: u32 = 8;

/// Maximum depth of the iterative `ffSampling` tree (`logn = 10` down to `logn = 1`).
const MAX_TREE_DEPTH: usize = 10;

/// Maximum rejection iterations inside `Sampler::next` (acceptance probability is > 0.5 per draw).
const MAX_SAMPLE_RETRIES: usize = 4_096;

/// Clamps a non-negative `ber_exp` shift count (`0..=i32::MAX`) to `[0, 63]` without branching.
#[inline]
pub(crate) const fn clamp_ber_exp_shift(shift_raw: u32) -> u32 {
    (shift_raw | (63_i32.wrapping_sub(shift_raw.cast_signed()) >> 31_u32).cast_unsigned()) & 0x3F
}

/// Copies `len` non-overlapping elements inside `slice` from `from_offset` to `to_offset`.
fn copy_disjoint(slice: &mut [Fpr], from_offset: usize, to_offset: usize, len: usize) {
    if from_offset == to_offset || len == 0 {
        return;
    }
    if from_offset < to_offset {
        let Some((left, right)) = slice.split_at_mut_checked(to_offset) else { return };
        let Some(source) = left.get(from_offset..from_offset.wrapping_add(len)) else { return };
        let Some((target, _)) = right.split_at_mut_checked(source.len()) else { return };
        #[expect(
            clippy::disallowed_methods,
            reason = "target has source.len() elements: it was cut by split_at_mut_checked above"
        )]
        target.copy_from_slice(source);
    } else {
        let Some((left, right)) = slice.split_at_mut_checked(from_offset) else { return };
        let Some(source) = right.get(..len) else { return };
        let Some(dst_tail) = left.get_mut(to_offset..) else { return };
        let Some((target, _)) = dst_tail.split_at_mut_checked(source.len()) else { return };
        #[expect(
            clippy::disallowed_methods,
            reason = "target has source.len() elements: it was cut by split_at_mut_checked above"
        )]
        target.copy_from_slice(source);
    }
}

/// Performs `poly_ldl_fft` directly on disjoint offset slices inside `flr`.
fn poly_ldl_at(
    flr: &mut [Fpr],
    logn: u32,
    g00_offset: usize,
    g01_offset: usize,
    g11_offset: usize,
) {
    let half_degree = 1_usize.wrapping_shl(logn.wrapping_sub(1));
    for index in 0..half_degree {
        let diag0 = flr.get(g00_offset.wrapping_add(index)).copied().unwrap_or(Fpr::ONE);
        let off_re = flr.get(g01_offset.wrapping_add(index)).copied().unwrap_or(Fpr::ZERO);
        let off_im = flr
            .get(g01_offset.wrapping_add(index).wrapping_add(half_degree))
            .copied()
            .unwrap_or(Fpr::ZERO);
        let diag1 = flr.get(g11_offset.wrapping_add(index)).copied().unwrap_or(Fpr::ZERO);
        let inv_diag0 = Fpr::ONE.div(diag0);
        let mu_re = off_re.mul(inv_diag0);
        let mu_im = off_im.mul(inv_diag0);
        let product = mu_re.mul(off_re).add(mu_im.mul(off_im));
        if let Some(slot) = flr.get_mut(g11_offset.wrapping_add(index)) {
            *slot = diag1.sub(product);
        }
        if let Some(slot) = flr.get_mut(g01_offset.wrapping_add(index)) {
            *slot = mu_re;
        }
        if let Some(slot) = flr.get_mut(g01_offset.wrapping_add(index).wrapping_add(half_degree)) {
            *slot = mu_im.neg();
        }
    }
}

/// Phase of one frame in the iterative `ffSampling` traversal.
#[derive(Clone, Copy, PartialEq, Eq)]
enum SamplePhase {
    /// Entry into node: compute LDL, split Gram matrix and `t1`, descend right child.
    Enter,
    /// Returned from right child: merge `z1`, update `t0`, split `t0`, descend left child.
    AfterRight,
    /// Returned from left child: merge `z0` into `t0` and pop frame.
    AfterLeft,
}

/// One stack frame in iterative `ffSampling` (offsets into `SignScratch::flr`, max `9 * 1024`).
#[derive(Clone, Copy)]
struct SampleFrame {
    /// Offset of `t0` (`2^logn` elements).
    t0_offset: u16,
    /// Offset of `t1` (`2^logn` elements).
    t1_offset: u16,
    /// Offset of `g00` (`2^logn` elements).
    g00_offset: u16,
    /// Offset of `g01` (`2^logn` elements).
    g01_offset: u16,
    /// Offset of `g11` (`2^logn` elements).
    g11_offset: u16,
    /// Offset of working area (`4 * 2^logn` elements, strictly greater than all above).
    work_offset: u16,
    /// Logarithmic degree at this tree level (`1..=10`).
    logn: u8,
    /// Current state-machine phase.
    phase: SamplePhase,
}

const _: () = assert!(
    size_of::<[SampleFrame; MAX_TREE_DEPTH]>() <= 160,
    "iterative ffSampling stack stays at most 160 bytes"
);

impl SampleFrame {
    /// Empty placeholder frame.
    const EMPTY: Self = Self {
        t0_offset: 0,
        t1_offset: 0,
        g00_offset: 0,
        g01_offset: 0,
        g11_offset: 0,
        work_offset: 0,
        logn: 0,
        phase: SamplePhase::Enter,
    };
}

/// Constant-time discrete Gaussian sampler backed by `SHAKE256_PRNG`.
#[clippy::has_significant_drop]
pub(crate) struct Sampler {
    /// Single-lane SHAKE256 PRNG.
    rng: ShakePrng,
    /// Inverse standard deviation `1 / sigma` for the active degree.
    inv_sigma: Fpr,
    /// Minimum standard deviation `sigma_min` for the active degree.
    sigma_min: Fpr,
    /// Top-level logarithmic degree (`9` or `10`).
    logn: u32,
}

impl Sampler {
    /// Initializes a sampler for `logn` (`9` for Falcon-512, `10` for Falcon-1024) from `seed`.
    pub(crate) fn new(logn: u32, seed: &[u8]) -> Self {
        let (inv_sigma, sigma_min) = if logn == LOGN_512 {
            (INV_SIGMA_512, SIGMA_MIN_512)
        } else {
            (INV_SIGMA_1024, SIGMA_MIN_1024)
        };
        Self { rng: ShakePrng::new(seed), inv_sigma, sigma_min, logn }
    }

    /// Samples one integer from `D_{Z, center, 1 / inv_sigma}` matching `fn-dsa-sign 0.3.0`.
    pub(crate) fn next(&mut self, center: Fpr, inv_sigma: Fpr) -> i32 {
        let floor_center = center.floor();
        let frac = center.sub(Fpr::from_i64(floor_center));
        let base = cast::truncate_i64_to_i32(floor_center);
        let half_inv_var = inv_sigma.square().half();
        let scale = inv_sigma.mul(self.sigma_min);
        for _ in 0..MAX_SAMPLE_RETRIES {
            let half_sample = self.gaussian0();
            let bit = i32::from(self.rng.next_u8() & 1);
            let offset =
                bit.wrapping_add(bit.wrapping_shl(1).wrapping_sub(1).wrapping_mul(half_sample));
            let term1 = Fpr::from_i64(i64::from(offset)).sub(frac).square().mul(half_inv_var);
            let term2 =
                Fpr::from_i64(i64::from(half_sample.wrapping_mul(half_sample))).mul(INV_2SQRSIGMA0);
            if self.ber_exp(term1.sub(term2), scale) {
                return base.wrapping_add(offset);
            }
        }
        base
    }

    /// Runs iterative `ffSampling` in place on `flr` laid out as `[g00, g01, g11, t0, t1, work]`.
    // reason: barrier keeping the explicit 10-frame state stack isolated from `sign_core` so
    // Cortex-M33 stack usage stays bounded well below 4 KB.
    #[inline(never)]
    pub(crate) fn ffsamp_fft(&mut self, flr: &mut [Fpr]) {
        let degree = 1_usize.wrapping_shl(self.logn);
        let degree_u16 = 1_u16.wrapping_shl(self.logn);
        let logn_u8 = cast::truncate_u32_to_u8(self.logn);
        let mut frames = [SampleFrame::EMPTY; MAX_TREE_DEPTH];
        if let Some(root) = frames.first_mut() {
            *root = SampleFrame {
                t0_offset: degree_u16.wrapping_mul(3),
                t1_offset: degree_u16.wrapping_mul(4),
                g00_offset: 0,
                g01_offset: degree_u16,
                g11_offset: degree_u16.wrapping_mul(2),
                work_offset: degree_u16.wrapping_mul(5),
                logn: logn_u8,
                phase: SamplePhase::Enter,
            };
        }
        let mut depth: usize = 1;
        let max_steps = degree.wrapping_mul(2);
        for _ in 0..max_steps {
            if depth == 0 {
                break;
            }
            depth = self.step_frame(flr, &mut frames, depth);
        }
    }

    /// Advances the iterative `ffSampling` state machine by one step and returns the new depth.
    fn step_frame(
        &mut self,
        flr: &mut [Fpr],
        frames: &mut [SampleFrame; MAX_TREE_DEPTH],
        depth: usize,
    ) -> usize {
        let current_index = depth.wrapping_sub(1);
        let frame = frames.get(current_index).copied().unwrap_or(SampleFrame::EMPTY);
        match frame.phase {
            SamplePhase::Enter => {
                if frame.logn == 1 {
                    self.sample_leaf(flr, frame);
                    return current_index;
                }
                let child = prepare_right_child(flr, frame);
                push_child_frame(frames, current_index, depth, SamplePhase::AfterRight, child)
            }
            SamplePhase::AfterRight => {
                let child = merge_right_and_prepare_left(flr, frame);
                push_child_frame(frames, current_index, depth, SamplePhase::AfterLeft, child)
            }
            SamplePhase::AfterLeft => {
                finish_left_child(flr, frame);
                current_index
            }
        }
    }

    /// Samples a non-negative integer from the half-Gaussian RCDT using 72 random bits via `u128`
    /// comparisons on 64-bit targets.
    #[cfg(target_pointer_width = "64")]
    fn gaussian0(&mut self) -> i32 {
        let low = u128::from(self.rng.next_u64());
        let high = u128::from(self.rng.next_u8());
        let sample = low | (high << 64_u32);
        let mut count: i32 = 0;
        for &entry in &GAUSS0_RCDT {
            let borrow = cast::truncate_u64_to_u32(cast::truncate_u128_to_u64(
                sample.wrapping_sub(entry) >> 127_u32,
            ));
            count = count.wrapping_add(borrow.cast_signed());
        }
        count
    }

    /// Samples a non-negative integer from the half-Gaussian RCDT using 72 random bits on 32-bit
    /// targets.
    #[cfg(not(target_pointer_width = "64"))]
    fn gaussian0(&mut self) -> i32 {
        let low = self.rng.next_u64();
        let high = u32::from(self.rng.next_u8());
        let limb0 = cast::truncate_u64_to_u32(low) & LIMB_24_MASK;
        let limb1 = cast::truncate_u64_to_u32(low >> 24) & LIMB_24_MASK;
        let limb2 = cast::truncate_u64_to_u32(low >> 48) | (high << 16_u32);
        let mut count: i32 = 0;
        for &[row_hi, row_mid, row_lo] in &GAUSS0_RCDT {
            let borrow0 = limb0.wrapping_sub(row_lo) >> 31_u32;
            let borrow1 = limb1.wrapping_sub(row_mid).wrapping_sub(borrow0) >> 31_u32;
            let borrow2 = limb2.wrapping_sub(row_hi).wrapping_sub(borrow1) >> 31_u32;
            count = count.wrapping_add(borrow2.cast_signed());
        }
        count
    }

    /// Samples a Bernoulli bit with probability `scale * exp(-exponent)` (`exponent >= 0`).
    fn ber_exp(&mut self, exponent: Fpr, scale: Fpr) -> bool {
        let whole = exponent.mul(INV_LOG2).trunc();
        let reduced = exponent.sub(Fpr::from_i64(whole).mul(LOG2));
        let shift_raw = cast::truncate_i64_to_i32(whole).cast_unsigned();
        let shift = clamp_ber_exp_shift(shift_raw);
        let threshold = fpr::ursh((reduced.expm_p63(scale) << 1).wrapping_sub(1), shift);
        for byte_index in 0..BER_EXP_BYTES {
            let sample = self.rng.next_u8();
            let bit_offset = 56_u32.wrapping_sub(byte_index.wrapping_shl(3));
            let limit = cast::truncate_u32_to_u8(cast::truncate_u64_to_u32(
                threshold.wrapping_shr(bit_offset),
            ));
            if sample != limit {
                return sample < limit;
            }
        }
        false
    }

    /// Executes the `logn == 1` leaf of `ffSampling`, bit-exact with `fn-dsa-sign 0.3.0`.
    fn sample_leaf(&mut self, flr: &mut [Fpr], frame: SampleFrame) {
        let g00_off = usize::from(frame.g00_offset);
        let g01_off = usize::from(frame.g01_offset);
        let g11_off = usize::from(frame.g11_offset);
        let t0_off = usize::from(frame.t0_offset);
        let t1_off = usize::from(frame.t1_offset);

        let g00_re = flr.get(g00_off).copied().unwrap_or(Fpr::ONE);
        let g01_re = flr.get(g01_off).copied().unwrap_or(Fpr::ZERO);
        let g01_im = flr.get(g01_off.wrapping_add(1)).copied().unwrap_or(Fpr::ZERO);
        let g11_re = flr.get(g11_off).copied().unwrap_or(Fpr::ONE);

        let inv_g00 = Fpr::ONE.div(g00_re);
        let mu_re = g01_re.mul(inv_g00);
        let mu_im = g01_im.mul(inv_g00);
        let zo_re = mu_re.mul(g01_re).add(mu_im.mul(g01_im));
        let l01_re = mu_re;
        let l01_im = mu_im.neg();
        let d11_re = g11_re.sub(zo_re);

        let w0 = flr.get(t1_off).copied().unwrap_or(Fpr::ZERO);
        let w1 = flr.get(t1_off.wrapping_add(1)).copied().unwrap_or(Fpr::ZERO);
        let leaf_right = d11_re.sqrt().mul(self.inv_sigma);
        let y0 = Fpr::from_i32(self.next(w0, leaf_right));
        let y1 = Fpr::from_i32(self.next(w1, leaf_right));

        let (diff_re, diff_im) = fft::flc_mul(w0.sub(y0), w1.sub(y1), l01_re, l01_im);
        let t0_0 = flr.get(t0_off).copied().unwrap_or(Fpr::ZERO);
        let t0_1 = flr.get(t0_off.wrapping_add(1)).copied().unwrap_or(Fpr::ZERO);
        let x0 = t0_0.add(diff_re);
        let x1 = t0_1.add(diff_im);
        if let Some(slot) = flr.get_mut(t1_off) {
            *slot = y0;
        }
        if let Some(slot) = flr.get_mut(t1_off.wrapping_add(1)) {
            *slot = y1;
        }
        let leaf_left = g00_re.sqrt().mul(self.inv_sigma);
        let z0 = Fpr::from_i32(self.next(x0, leaf_left));
        let z1 = Fpr::from_i32(self.next(x1, leaf_left));
        if let Some(slot) = flr.get_mut(t0_off) {
            *slot = z0;
        }
        if let Some(slot) = flr.get_mut(t0_off.wrapping_add(1)) {
            *slot = z1;
        }
    }
}

/// Updates the parent frame phase and pushes `child` onto the explicit `ffSampling` stack.
fn push_child_frame(
    frames: &mut [SampleFrame; MAX_TREE_DEPTH],
    current_index: usize,
    depth: usize,
    next_phase: SamplePhase,
    child: SampleFrame,
) -> usize {
    if let Some(slot) = frames.get_mut(current_index) {
        slot.phase = next_phase;
    }
    if let Some(slot) = frames.get_mut(depth) {
        *slot = child;
        return depth.wrapping_add(1);
    }
    depth
}

/// Executes phase 1 (`Enter`) of an internal node (`logn >= 2`) and returns its right child frame.
fn prepare_right_child(flr: &mut [Fpr], frame: SampleFrame) -> SampleFrame {
    let logn = u32::from(frame.logn);
    let degree_u16 = 1_u16.wrapping_shl(logn);
    let half_u16 = degree_u16 >> 1_u32;
    let degree = usize::from(degree_u16);
    let half_degree = usize::from(half_u16);
    let g00_off = usize::from(frame.g00_offset);
    let g01_off = usize::from(frame.g01_offset);
    let g11_off = usize::from(frame.g11_offset);
    let t1_off = usize::from(frame.t1_offset);
    let work_off = usize::from(frame.work_offset);

    poly_ldl_at(flr, logn, g00_off, g01_off, g11_off);

    // Split `g00` into `work[0..hn]` and `work[hn..n]`, then copy back over `g00`.
    if let Some((prefix, work)) = flr.split_at_mut_checked(work_off)
        && let Some(g00_source) = prefix.get(g00_off..g00_off.wrapping_add(degree))
        && let Some((w0, rest)) = work.split_at_mut_checked(half_degree)
        && let Some(w1) = rest.get_mut(..half_degree)
    {
        fft::poly_split_selfadj(logn, w0, w1, g00_source);
    }
    copy_disjoint(flr, work_off, g00_off, degree);

    // Split `g11` into `work[0..hn]` and `work[hn..n]`, then copy back over `g11`.
    if let Some((prefix, work)) = flr.split_at_mut_checked(work_off)
        && let Some(g11_source) = prefix.get(g11_off..g11_off.wrapping_add(degree))
        && let Some((w0, rest)) = work.split_at_mut_checked(half_degree)
        && let Some(w1) = rest.get_mut(..half_degree)
    {
        fft::poly_split_selfadj(logn, w0, w1, g11_source);
    }
    copy_disjoint(flr, work_off, g11_off, degree);

    // Save `l10` (`g01`) into `work[0..n]`, and populate `left_11` / `right_11` into `g01`.
    copy_disjoint(flr, g01_off, work_off, degree);
    copy_disjoint(flr, g00_off, g01_off, half_degree);
    copy_disjoint(flr, g11_off, g01_off.wrapping_add(half_degree), half_degree);

    // Split `t1` into `work[n..n+hn]` and `work[n+hn..2*n]`.
    if let Some((prefix, work)) = flr.split_at_mut_checked(work_off)
        && let Some(t1_source) = prefix.get(t1_off..t1_off.wrapping_add(degree))
        && let Some(after_l10) = work.get_mut(degree..)
        && let Some((w0, rest)) = after_l10.split_at_mut_checked(half_degree)
        && let Some(w1) = rest.get_mut(..half_degree)
    {
        fft::poly_split(logn, w0, w1, t1_source);
    }

    SampleFrame {
        t0_offset: frame.work_offset.wrapping_add(degree_u16),
        t1_offset: frame.work_offset.wrapping_add(degree_u16).wrapping_add(half_u16),
        g00_offset: frame.g11_offset,
        g01_offset: frame.g11_offset.wrapping_add(half_u16),
        g11_offset: frame.g01_offset.wrapping_add(half_u16),
        work_offset: frame.work_offset.wrapping_add(degree_u16.wrapping_mul(2)),
        logn: frame.logn.wrapping_sub(1),
        phase: SamplePhase::Enter,
    }
}

/// Executes phase 2 (`AfterRight`) of an internal node and returns its left child frame.
fn merge_right_and_prepare_left(flr: &mut [Fpr], frame: SampleFrame) -> SampleFrame {
    let logn = u32::from(frame.logn);
    let degree_u16 = 1_u16.wrapping_shl(logn);
    let half_u16 = degree_u16 >> 1_u32;
    let degree = usize::from(degree_u16);
    let half_degree = usize::from(half_u16);
    let t0_off = usize::from(frame.t0_offset);
    let t1_off = usize::from(frame.t1_offset);
    let work_off = usize::from(frame.work_offset);

    // Merge `w0` (`work[n..n+hn]`) and `w1` (`work[n+hn..2*n]`) into `z1` (`work[2*n..3*n]`).
    if let Some(work) = flr.get_mut(work_off..)
        && let Some((_, after_l10)) = work.split_at_mut_checked(degree)
        && let Some((w0, rest)) = after_l10.split_at_mut_checked(half_degree)
        && let Some((w1, z1)) = rest.split_at_mut_checked(half_degree)
    {
        fft::poly_merge(logn, z1, w0, w1);
    }

    // `w` (`work[n..2*n]`) <- `t1 - z1`; `t1` <- `z1`; `l10` (`work[0..n]`) *= `w`; `t0` += `l10`.
    copy_disjoint(flr, t1_off, work_off.wrapping_add(degree), degree);
    if let Some(work) = flr.get_mut(work_off..)
        && let Some((l10, rest)) = work.split_at_mut_checked(degree)
        && let Some((diff_w, z1)) = rest.split_at_mut_checked(degree)
        && let Some(z1_slice) = z1.get(..degree)
    {
        fft::poly_sub(diff_w, z1_slice);
        fft::poly_mul(logn, l10, diff_w);
    }
    copy_disjoint(flr, work_off.wrapping_add(degree.wrapping_mul(2)), t1_off, degree);
    if let Some((prefix, work)) = flr.split_at_mut_checked(work_off)
        && let Some(t0_slice) = prefix.get_mut(t0_off..t0_off.wrapping_add(degree))
        && let Some(l10) = work.get(..degree)
    {
        fft::poly_add(t0_slice, l10);
    }

    // Split updated `t0` into `work[0..hn]` and `work[hn..n]`.
    if let Some((prefix, work)) = flr.split_at_mut_checked(work_off)
        && let Some(t0_source) = prefix.get(t0_off..t0_off.wrapping_add(degree))
        && let Some((w0, rest)) = work.split_at_mut_checked(half_degree)
        && let Some(w1) = rest.get_mut(..half_degree)
    {
        fft::poly_split(logn, w0, w1, t0_source);
    }

    SampleFrame {
        t0_offset: frame.work_offset,
        t1_offset: frame.work_offset.wrapping_add(half_u16),
        g00_offset: frame.g00_offset,
        g01_offset: frame.g00_offset.wrapping_add(half_u16),
        g11_offset: frame.g01_offset,
        work_offset: frame.work_offset.wrapping_add(degree_u16),
        logn: frame.logn.wrapping_sub(1),
        phase: SamplePhase::Enter,
    }
}

/// Executes phase 3 (`AfterLeft`) of an internal node: merges `work[0..hn]` and `work[hn..n]` into
/// `t0`.
fn finish_left_child(flr: &mut [Fpr], frame: SampleFrame) {
    let logn = u32::from(frame.logn);
    let degree = 1_usize.wrapping_shl(logn);
    let half_degree = degree >> 1_u32;
    let t0_off = usize::from(frame.t0_offset);
    let work_off = usize::from(frame.work_offset);
    if let Some((prefix, work)) = flr.split_at_mut_checked(work_off)
        && let Some(t0_target) = prefix.get_mut(t0_off..t0_off.wrapping_add(degree))
        && let Some((w0, rest)) = work.split_at_checked(half_degree)
        && let Some(w1) = rest.get(..half_degree)
    {
        fft::poly_merge(logn, t0_target, w0, w1);
    }
}

impl Zeroize for Sampler {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn zeroize(&mut self) {
        self.rng.zeroize();
        self.inv_sigma.zeroize();
        self.sigma_min.zeroize();
        self.logn.zeroize();
    }
}

impl Drop for Sampler {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl ZeroizeOnDrop for Sampler {}

impl fmt::Debug for Sampler {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Sampler(<redacted>)")
    }
}
