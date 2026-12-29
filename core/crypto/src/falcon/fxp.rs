//! 32.32 signed fixed-point arithmetic (`Fxr`, `Fxc`) and fixed-point FFT for Falcon keygen.

use core::fmt;

use zeroize::Zeroize;

use crate::cast;

/// Signed 32.32 fixed-point value (`raw / 2^32` in two's complement).
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub(crate) struct Fxr(u64);

const _: () = assert!(
    size_of::<Fxr>() == size_of::<u64>() && align_of::<Fxr>() == align_of::<u64>(),
    "Fxr has exact u64 layout"
);

/// Boundary bit index separating the two restoring-division loops in [`Fxr::div`].
const DIV_UPPER_STOP: u32 = 33;

impl Zeroize for Fxr {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn zeroize(&mut self) {
        self.0.zeroize();
    }
}

impl fmt::Debug for Fxr {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Fxr(<redacted>)")
    }
}

/// Complex fixed-point value (`re + i * im`).
#[derive(Clone, Copy)]
struct Fxc {
    /// Real part.
    re: Fxr,
    /// Imaginary part.
    im: Fxr,
}

impl Fxr {
    /// Fixed-point zero.
    pub(crate) const ZERO: Self = Self(0);

    /// Wraps a raw scaled-by-`2^32` representation.
    #[inline]
    pub(crate) const fn from_scaled32(raw: u64) -> Self {
        Self(raw)
    }

    /// Converts an `i32` into an exact fixed-point value.
    #[inline]
    pub(crate) fn from_i32(integer: i32) -> Self {
        Self(u64::from(integer.cast_unsigned()) << 32)
    }

    /// Returns whether `self < other` in signed fixed-point order.
    #[inline]
    pub(crate) const fn lt(self, other: Self) -> bool {
        self.0.cast_signed() < other.0.cast_signed()
    }

    /// Rounds `self` to the nearest integer (half-integers round up).
    #[inline]
    pub(crate) const fn round(self) -> i32 {
        let biased = self.0.wrapping_add(0x8000_0000);
        cast::truncate_i64_to_i32(biased.cast_signed() >> 32)
    }

    /// Wrapping addition.
    #[inline]
    pub(crate) const fn add(self, other: Self) -> Self {
        Self(self.0.wrapping_add(other.0))
    }

    /// Wrapping subtraction.
    #[inline]
    pub(crate) const fn sub(self, other: Self) -> Self {
        Self(self.0.wrapping_sub(other.0))
    }

    /// Wrapping negation.
    #[inline]
    pub(crate) const fn neg(self) -> Self {
        Self(self.0.wrapping_neg())
    }

    /// Constant-time 32.32 fixed-point multiplication via native `i128` widening multiply.
    #[cfg(any(target_arch = "x86_64", target_arch = "aarch64", target_arch = "arm64ec"))]
    #[inline]
    pub(crate) fn mul(self, other: Self) -> Self {
        let prod = i128::from(self.0.cast_signed()).wrapping_mul(i128::from(other.0.cast_signed()));
        Self(cast::truncate_u128_to_u64((prod >> 32_u32).cast_unsigned()))
    }

    /// Constant-time 32.32 fixed-point multiplication using 32-bit limb products.
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64", target_arch = "arm64ec")))]
    #[inline]
    pub(crate) fn mul(self, other: Self) -> Self {
        let left_low = u64::from(cast::truncate_u64_to_u32(self.0));
        let left_high = i64::from(cast::truncate_u64_to_u32(self.0 >> 32).cast_signed());
        let right_low = u64::from(cast::truncate_u64_to_u32(other.0));
        let right_high = i64::from(cast::truncate_u64_to_u32(other.0 >> 32).cast_signed());
        let z0 = left_low.wrapping_mul(right_low) >> 32_u32;
        let z1 = left_low.cast_signed().wrapping_mul(right_high).cast_unsigned();
        let z2 = left_high.wrapping_mul(right_low.cast_signed()).cast_unsigned();
        let high_prod = cast::truncate_i64_to_i32(left_high)
            .wrapping_mul(cast::truncate_i64_to_i32(right_high));
        let z3 = u64::from(high_prod.cast_unsigned()) << 32_u32;
        Self(z0.wrapping_add(z1).wrapping_add(z2).wrapping_add(z3))
    }

    /// Squaring.
    #[inline]
    pub(crate) fn sqr(self) -> Self {
        self.mul(self)
    }

    /// Halving with round-half-up.
    #[inline]
    pub(crate) const fn half(self) -> Self {
        let rounded = self.0.wrapping_add(1);
        Self((rounded.cast_signed() >> 1).cast_unsigned())
    }

    /// Multiplication by `2^shift` (`0 <= shift < 64`).
    #[inline]
    pub(crate) const fn mul2e(self, shift: u32) -> Self {
        Self(self.0.wrapping_shl(shift))
    }

    /// Bit-exact constant-time fixed-point division matching `fn-dsa-kgen 0.3.0`.
    pub(crate) const fn div(self, other: Self) -> Self {
        let sign_x = (self.0.cast_signed() >> 63).cast_unsigned();
        let abs_x = (self.0 ^ sign_x).wrapping_sub(sign_x);
        let sign_y = (other.0.cast_signed() >> 63).cast_unsigned();
        let abs_y = (other.0 ^ sign_y).wrapping_sub(sign_y);

        let mut quot: u64 = 0;
        let mut numer = abs_x >> 31_u32;
        let mut bit: u32 = 64;
        // Bound: `bit` counts down from 64 to 33 (31 iterations).
        while bit > DIV_UPPER_STOP {
            bit = bit.wrapping_sub(1);
            let not_borrow = (numer.wrapping_sub(abs_y) >> 63_u32).wrapping_sub(1);
            quot = (quot << 1_u32) | (not_borrow & 1);
            numer = numer.wrapping_sub(abs_y & not_borrow);
            numer <<= 1_u32;
            numer |= abs_x.wrapping_shr(bit.wrapping_sub(DIV_UPPER_STOP)) & 1;
        }
        // Bound: `bit` counts down from 33 to 0 (33 iterations).
        while bit > 0 {
            bit = bit.wrapping_sub(1);
            let not_borrow = (numer.wrapping_sub(abs_y) >> 63_u32).wrapping_sub(1);
            quot = (quot << 1_u32) | (not_borrow & 1);
            numer = numer.wrapping_sub(abs_y & not_borrow);
            numer <<= 1_u32;
        }
        let round_bit = (numer.wrapping_sub(abs_y) >> 63_u32) ^ 1;
        quot = quot.wrapping_add(round_bit);
        let sign = sign_x ^ sign_y;
        Self((quot ^ sign).wrapping_sub(sign))
    }
}

impl Fxc {
    /// Adds `self` and `other`.
    #[inline]
    const fn add(self, other: Self) -> Self {
        Self { re: self.re.add(other.re), im: self.im.add(other.im) }
    }

    /// Subtracts `other` from `self`.
    #[inline]
    const fn sub(self, other: Self) -> Self {
        Self { re: self.re.sub(other.re), im: self.im.sub(other.im) }
    }

    /// Halves both parts.
    #[inline]
    const fn half(self) -> Self {
        Self { re: self.re.half(), im: self.im.half() }
    }

    /// Complex conjugate.
    #[inline]
    const fn conj(self) -> Self {
        Self { re: self.re, im: self.im.neg() }
    }

    /// Karatsuba complex multiplication matching `fn-dsa-kgen 0.3.0` bit-for-bit.
    #[inline]
    fn mul(self, other: Self) -> Self {
        let z0 = self.re.mul(other.re);
        let z1 = self.im.mul(other.im);
        let z2 = self.re.add(self.im).mul(other.re.add(other.im));
        Self { re: z0.sub(z1), im: z2.sub(z0.add(z1)) }
    }
}

/// Returns the fixed-point twiddle root for `(blocks, block)` (`blocks = 2^level` in `2..=512`,
/// `0 <= block < blocks / 2`), applying quarter-turn symmetry for odd `block`.
#[inline]
fn gm_fxp_root(blocks: usize, block: usize) -> Fxc {
    let flat = (blocks >> 2_u32).wrapping_add(block >> 1_u32);
    let [re_word, im_word] = GM_FXP.get(flat).copied().unwrap_or([0, 0]);
    let re = Fxr::from_scaled32(u64::from(re_word));
    let im = Fxr::from_scaled32(u64::from(im_word));
    if (block & 1) == 0 { Fxc { re, im } } else { Fxc { re: im.neg(), im: re } }
}

/// Applies one forward fixed-point FFT butterfly layer over `blocks` blocks of size `span`.
fn vect_fft_layer(re_all: &mut [Fxr], im_all: &mut [Fxr], blocks: usize, span: usize) {
    let half_blocks = blocks >> 1_u32;
    let half_span = span >> 1_u32;
    if half_span == 1 {
        let (re_pairs, _) = re_all.as_chunks_mut::<2>();
        let (im_pairs, _) = im_all.as_chunks_mut::<2>();
        let mut block: usize = 0;
        // reason: `re_pairs` and `im_pairs` both have length `half_blocks`.
        for ([x_re, y_re], [x_im, y_im]) in re_pairs.iter_mut().zip(im_pairs) {
            let root = gm_fxp_root(blocks, block);
            let first = Fxc { re: *x_re, im: *x_im };
            let second = Fxc { re: *y_re, im: *y_im };
            let prod = root.mul(second);
            let sum = first.add(prod);
            let diff = first.sub(prod);
            *x_re = sum.re;
            *x_im = sum.im;
            *y_re = diff.re;
            *y_im = diff.im;
            block = block.wrapping_add(1);
        }
        return;
    }
    for block in 0..half_blocks {
        let root = gm_fxp_root(blocks, block);
        let base = block.wrapping_mul(span);
        let end = base.wrapping_add(span);
        let Some(re_slice) = re_all.get_mut(base..end) else { return };
        let Some(im_slice) = im_all.get_mut(base..end) else { return };
        let Some((re_lo, re_hi)) = re_slice.split_at_mut_checked(half_span) else { return };
        let Some((im_lo, im_hi)) = im_slice.split_at_mut_checked(half_span) else { return };
        // reason: all four slices have length `half_span`.
        for ((x_re, x_im), (y_re, y_im)) in
            re_lo.iter_mut().zip(im_lo).zip(re_hi.iter_mut().zip(im_hi))
        {
            let first = Fxc { re: *x_re, im: *x_im };
            let second = Fxc { re: *y_re, im: *y_im };
            let prod = root.mul(second);
            let sum = first.add(prod);
            let diff = first.sub(prod);
            *x_re = sum.re;
            *x_im = sum.im;
            *y_re = diff.re;
            *y_im = diff.im;
        }
    }
}

/// Applies one inverse fixed-point FFT butterfly layer at stride `half_span`.
fn vect_ifft_layer(re_all: &mut [Fxr], im_all: &mut [Fxr], blocks: usize, half_span: usize) {
    let half_blocks = blocks >> 1_u32;
    let span = half_span.wrapping_shl(1);
    if half_span == 1 {
        let (re_pairs, _) = re_all.as_chunks_mut::<2>();
        let (im_pairs, _) = im_all.as_chunks_mut::<2>();
        let mut block: usize = 0;
        // reason: `re_pairs` and `im_pairs` both have length `half_blocks`.
        for ([x_re, y_re], [x_im, y_im]) in re_pairs.iter_mut().zip(im_pairs) {
            let root = gm_fxp_root(blocks, block).conj();
            let first = Fxc { re: *x_re, im: *x_im };
            let second = Fxc { re: *y_re, im: *y_im };
            let sum_half = first.add(second).half();
            let diff_rot = root.mul(first.sub(second).half());
            *x_re = sum_half.re;
            *x_im = sum_half.im;
            *y_re = diff_rot.re;
            *y_im = diff_rot.im;
            block = block.wrapping_add(1);
        }
        return;
    }
    for block in 0..half_blocks {
        let root = gm_fxp_root(blocks, block).conj();
        let base = block.wrapping_mul(span);
        let end = base.wrapping_add(span);
        let Some(re_slice) = re_all.get_mut(base..end) else { return };
        let Some(im_slice) = im_all.get_mut(base..end) else { return };
        let Some((re_lo, re_hi)) = re_slice.split_at_mut_checked(half_span) else { return };
        let Some((im_lo, im_hi)) = im_slice.split_at_mut_checked(half_span) else { return };
        // reason: all four slices have length `half_span`.
        for ((x_re, x_im), (y_re, y_im)) in
            re_lo.iter_mut().zip(im_lo).zip(re_hi.iter_mut().zip(im_hi))
        {
            let first = Fxc { re: *x_re, im: *x_im };
            let second = Fxc { re: *y_re, im: *y_im };
            let sum_half = first.add(second).half();
            let diff_rot = root.mul(first.sub(second).half());
            *x_re = sum_half.re;
            *x_im = sum_half.im;
            *y_re = diff_rot.re;
            *y_im = diff_rot.im;
        }
    }
}

/// Converts a real fixed-point polynomial of degree `2^logn` to FFT representation in place.
pub(crate) fn vect_fft(logn: u32, poly: &mut [Fxr]) {
    if logn < 2 {
        return;
    }
    let degree = 1_usize.wrapping_shl(logn);
    let half_degree = degree >> 1_u32;
    let Some((re_all, im_all)) = poly.split_at_mut_checked(half_degree) else { return };
    let Some(im_all) = im_all.get_mut(..half_degree) else { return };
    let mut span = half_degree;
    for level in 1..logn {
        let blocks = 1_usize.wrapping_shl(level);
        vect_fft_layer(re_all, im_all, blocks, span);
        span >>= 1_u32;
    }
}

/// Converts a fixed-point polynomial of degree `2^logn` from FFT back to coefficient form.
pub(crate) fn vect_ifft(logn: u32, poly: &mut [Fxr]) {
    if logn < 2 {
        return;
    }
    let degree = 1_usize.wrapping_shl(logn);
    let half_degree = degree >> 1_u32;
    let Some((re_all, im_all)) = poly.split_at_mut_checked(half_degree) else { return };
    let Some(im_all) = im_all.get_mut(..half_degree) else { return };
    let mut half_span: usize = 1;
    for level in (1..logn).rev() {
        let blocks = 1_usize.wrapping_shl(level);
        vect_ifft_layer(re_all, im_all, blocks, half_span);
        half_span = half_span.wrapping_shl(1);
    }
}

/// Converts small signed coefficients `source` into fixed-point `target`.
pub(crate) fn vect_to_fxr(target: &mut [Fxr], source: &[i8]) {
    // reason: callers pass equal-degree slices of length `2^logn`.
    for (slot, &coeff) in target.iter_mut().zip(source) {
        *slot = Fxr::from_i32(i32::from(coeff));
    }
}

/// Adds `right` into `left`.
pub(crate) fn vect_add(left: &mut [Fxr], right: &[Fxr]) {
    // reason: callers pass equal-degree slices of length `2^logn`.
    for (slot, &other) in left.iter_mut().zip(right) {
        *slot = slot.add(other);
    }
}

/// Multiplies every element of `poly` by the real constant `factor`.
pub(crate) fn vect_mul_realconst(poly: &mut [Fxr], factor: Fxr) {
    for slot in poly.iter_mut() {
        *slot = slot.mul(factor);
    }
}

/// Multiplies every element of `poly` by `2^shift`.
pub(crate) fn vect_mul2e(poly: &mut [Fxr], shift: u32) {
    for slot in poly.iter_mut() {
        *slot = slot.mul2e(shift);
    }
}

/// Pointwise multiplies `left` by `right` in FFT representation.
pub(crate) fn vect_mul_fft(logn: u32, left: &mut [Fxr], right: &[Fxr]) {
    let half_degree = 1_usize.wrapping_shl(logn.wrapping_sub(1));
    let Some((left_re, left_im)) = left.split_at_mut_checked(half_degree) else { return };
    let Some((right_re, right_im)) = right.split_at_checked(half_degree) else { return };
    let Some(left_im) = left_im.get_mut(..half_degree) else { return };
    let Some(right_im) = right_im.get(..half_degree) else { return };
    // reason: all four slices have length `half_degree`.
    for ((a_re, a_im), (&b_re, &b_im)) in
        left_re.iter_mut().zip(left_im).zip(right_re.iter().zip(right_im))
    {
        let prod = Fxc { re: *a_re, im: *a_im }.mul(Fxc { re: b_re, im: b_im });
        *a_re = prod.re;
        *a_im = prod.im;
    }
}

/// Converts `poly` into its Hermitian adjoint in FFT representation.
pub(crate) fn vect_adj_fft(logn: u32, poly: &mut [Fxr]) {
    let half_degree = 1_usize.wrapping_shl(logn.wrapping_sub(1));
    let Some(imag_part) = poly.get_mut(half_degree..half_degree.wrapping_shl(1)) else { return };
    for slot in imag_part.iter_mut() {
        *slot = slot.neg();
    }
}

/// Multiplies `left` by the half-size self-adjoint FFT vector `right`.
pub(crate) fn vect_mul_selfadj_fft(logn: u32, left: &mut [Fxr], right: &[Fxr]) {
    let half_degree = 1_usize.wrapping_shl(logn.wrapping_sub(1));
    let Some((left_re, left_im)) = left.split_at_mut_checked(half_degree) else { return };
    let Some(left_im) = left_im.get_mut(..half_degree) else { return };
    let Some(right_re) = right.get(..half_degree) else { return };
    // reason: all three slices have length `half_degree`.
    for ((a_re, a_im), &factor) in left_re.iter_mut().zip(left_im).zip(right_re) {
        *a_re = a_re.mul(factor);
        *a_im = a_im.mul(factor);
    }
}

/// Divides `left` by the half-size self-adjoint FFT vector `right`.
pub(crate) fn vect_div_selfadj_fft(logn: u32, left: &mut [Fxr], right: &[Fxr]) {
    let half_degree = 1_usize.wrapping_shl(logn.wrapping_sub(1));
    let Some((left_re, left_im)) = left.split_at_mut_checked(half_degree) else { return };
    let Some(left_im) = left_im.get_mut(..half_degree) else { return };
    let Some(right_re) = right.get(..half_degree) else { return };
    // reason: all three slices have length `half_degree`.
    for ((a_re, a_im), &denom) in left_re.iter_mut().zip(left_im).zip(right_re) {
        *a_re = a_re.div(denom);
        *a_im = a_im.div(denom);
    }
}

/// Computes `target = left * adj(left) + right * adj(right)` (self-adjoint, half length).
pub(crate) fn vect_norm_fft(logn: u32, target: &mut [Fxr], left: &[Fxr], right: &[Fxr]) {
    let half_degree = 1_usize.wrapping_shl(logn.wrapping_sub(1));
    let Some(target_re) = target.get_mut(..half_degree) else { return };
    let Some((left_re, left_im)) = left.split_at_checked(half_degree) else { return };
    let Some((right_re, right_im)) = right.split_at_checked(half_degree) else { return };
    let Some(left_im) = left_im.get(..half_degree) else { return };
    let Some(right_im) = right_im.get(..half_degree) else { return };
    // reason: all five slices have length `half_degree`.
    for ((slot, (&a_re, &a_im)), (&b_re, &b_im)) in
        target_re.iter_mut().zip(left_re.iter().zip(left_im)).zip(right_re.iter().zip(right_im))
    {
        *slot = a_re.sqr().add(a_im.sqr()).add(b_re.sqr()).add(b_im.sqr());
    }
}

/// Computes `target = 2^shift / (left * adj(left) + right * adj(right))` (self-adjoint).
pub(crate) fn vect_invnorm_fft(
    logn: u32,
    target: &mut [Fxr],
    left: &[Fxr],
    right: &[Fxr],
    shift: u32,
) {
    let half_degree = 1_usize.wrapping_shl(logn.wrapping_sub(1));
    let numer = Fxr::from_i32(1_i32.wrapping_shl(shift));
    let Some(target_re) = target.get_mut(..half_degree) else { return };
    let Some((left_re, left_im)) = left.split_at_checked(half_degree) else { return };
    let Some((right_re, right_im)) = right.split_at_checked(half_degree) else { return };
    let Some(left_im) = left_im.get(..half_degree) else { return };
    let Some(right_im) = right_im.get(..half_degree) else { return };
    // reason: all five slices have length `half_degree`.
    for ((slot, (&a_re, &a_im)), (&b_re, &b_im)) in
        target_re.iter_mut().zip(left_re.iter().zip(left_im)).zip(right_re.iter().zip(right_im))
    {
        let norm = a_re.sqr().add(a_im.sqr()).add(b_re.sqr().add(b_im.sqr()));
        *slot = numer.div(norm);
    }
}

const _: () = assert!(size_of::<[[u32; 2]; 256]>() == 2_048, "compacted GM_FXP is 2 KiB");

/// Compacted even-indexed 32.32 fixed-point FFT twiddle factors `[re, im]` (`2 KiB`).
static GM_FXP: [[u32; 2]; 256] = [
    [3_037_000_500, 3_037_000_500],
    [3_968_032_378, 1_643_612_827],
    [4_212_440_704, 837_906_553],
    [2_386_155_981, 3_571_134_792],
    [4_274_285_855, 420_980_412],
    [2_724_698_408, 3_320_054_617],
    [3_787_822_988, 2_024_633_568],
    [1_246_763_195, 4_110_027_446],
    [4_289_793_820, 210_744_057],
    [2_884_323_748, 3_182_360_851],
    [3_882_604_450, 1_836_335_144],
    [1_446_930_903, 4_043_900_968],
    [4_166_252_509, 1_043_591_926],
    [2_208_054_473, 3_683_916_329],
    [3_449_750_080, 2_558_509_031],
    [630_202_589, 4_248_480_760],
    [4_293_673_732, 105_403_774],
    [2_961_554_089, 3_110_617_535],
    [3_926_501_002, 1_740_498_191],
    [1_545_737_412, 4_007_173_558],
    [4_190_608_739, 941_032_661],
    [2_297_797_281, 3_628_618_433],
    [3_511_500_034, 2_473_077_351],
    [734_275_721, 4_231_735_252],
    [4_262_667_143, 525_749_847],
    [2_642_399_561, 3_385_922_125],
    [3_736_995_171, 2_116_981_616],
    [1_145_522_571, 4_139_386_683],
    [4_078_192_482, 1_347_252_816],
    [1_931_065_957, 3_836_369_162],
    [3_252_187_232, 2_805_355_999],
    [315_957_395, 4_283_329_896],
    [4_294_643_893, 52_705_856],
    [2_999_503_152, 3_074_040_487],
    [3_947_563_934, 1_692_182_927],
    [1_594_795_204, 3_987_903_250],
    [4_201_841_112, 889_536_587],
    [2_342_152_991, 3_600_147_697],
    [3_541_584_088, 2_429_799_626],
    [786_150_333, 4_222_405_917],
    [4_268_797_931, 473_400_776],
    [2_683_751_066, 3_353_240_863],
    [3_762_692_404, 2_070_963_532],
    [1_196_232_957, 4_125_017_671],
    [4_094_418_266, 1_297_105_676],
    [1_977_998_702, 3_812_383_140],
    [3_286_368_382, 2_765_235_421],
    [368_496_651, 4_279_130_086],
    [4_286_884_652, 263_370_557],
    [2_845_054_101, 3_217_516_315],
    [3_859_777_440, 1_883_842_400],
    [1_397_197_066, 4_061_352_537],
    [4_153_132_319, 1_094_639_673],
    [2_162_680_890, 3_710_735_162],
    [3_418_093_478, 2_600_650_120],
    [578_019_742, 4_255_894_413],
    [4_240_427_302, 682_290_530],
    [2_515_982_640, 3_480_887_161],
    [3_656_542_712, 2_253_095_531],
    [992_387_019, 4_178_745_276],
    [4_025_840_401, 1_496_446_837],
    [1_788_551_342, 3_904_846_754],
    [3_146_726_136, 2_923_159_027],
    [158_085_819, 4_292_056_960],
    [4_294_886_444, 26_353_424],
    [3_018_308_645, 3_055_578_014],
    [3_957_872_662, 1_667_929_275],
    [1_619_234_497, 3_978_042_699],
    [4_207_220_108, 863_737_830],
    [2_364_198_992, 3_585_708_745],
    [3_556_426_389, 2_408_023_134],
    [812_043_729, 4_217_502_704],
    [4_271_622_305, 447_199_012],
    [2_704_275_644, 3_336_710_553],
    [3_775_328_765, 2_047_837_100],
    [1_221_521_071, 4_117_600_071],
    [4_102_300_081, 1_271_958_380],
    [2_001_353_810, 3_800_174_601],
    [3_303_273_682, 2_745_018_589],
    [394_745_962, 4_276_788_480],
    [4_288_419_964, 237_061_769],
    [2_864_742_853, 3_199_998_822],
    [3_871_263_820, 1_860_123_788],
    [1_422_090_755, 4_052_703_044],
    [4_159_770_720, 1_069_135_926],
    [2_185_408_821, 3_697_395_348],
    [3_433_986_423, 2_579_628_136],
    [604_122_538, 4_252_267_634],
    [4_244_533_933, 656_258_914],
    [2_537_293_599, 3_465_383_855],
    [3_670_298_613, 2_230_616_993],
    [1_018_008_636, 4_172_577_440],
    [4_034_946_641, 1_471_716_574],
    [1_812_477_362, 3_893_798_902],
    [3_164_603_066, 2_903_796_051],
    [184_418_409, 4_291_006_167],
    [4_292_946_160, 131_747_276],
    [2_942_411_948, 3_128_730_733],
    [3_915_747_591, 1_764_557_983],
    [1_521_120_759, 4_016_582_591],
    [4_184_755_784, 966_728_038],
    [2_275_489_241, 3_642_649_144],
    [3_496_259_414, 2_494_576_955],
    [708_296_459, 4_236_161_021],
    [4_259_360_959, 551_895_183],
    [2_621_574_191, 3_402_071_844],
    [3_723_935_269, 2_139_871_536],
    [1_120_102_207, 4_146_337_555],
    [4_069_849_124, 1_372_250_773],
    [1_907_490_086, 3_848_145_741],
    [3_234_912_670, 2_825_258_235],
    [289_669_429, 4_285_187_942],
    [4_281_310_585, 342_233_465],
    [2_785_348_143, 3_269_339_351],
    [3_824_448_145, 1_954_569_124],
    [1_322_204_136, 4_086_382_299],
    [4_132_279_966, 1_170_899_806],
    [2_094_011_993, 3_749_914_379],
    [3_369_644_927, 2_663_125_446],
    [499_584_716, 4_265_812_840],
    [4_227_150_159, 760_227_338],
    [2_451_484_637, 3_526_608_449],
    [3_614_451_106, 2_320_018_810],
    [915_301_854, 4_196_303_920],
    [3_997_613_658, 1_570_295_869],
    [1_716_372_869, 3_937_106_583],
    [3_092_387_225, 2_980_584_729],
    [79_056_303, 4_294_239_650],
    [4_294_947_083, 13_176_774],
    [3_027_668_821, 3_046_303_593],
    [3_962_971_170, 1_655_778_843],
    [1_631_431_340, 3_973_056_236],
    [4_209_850_218, 850_826_195],
    [2_375_188_665, 3_578_438_609],
    [3_563_797_363, 2_397_100_839],
    [824_979_024, 4_214_991_540],
    [4_272_974_189, 434_091_755],
    [2_714_499_801, 3_328_398_249],
    [3_781_593_674, 2_036_244_917],
    [1_234_147_941, 4_113_833_119],
    [4_106_183_088, 1_259_366_714],
    [2_013_003_163, 3_794_016_650],
    [3_311_679_735, 2_734_871_369],
    [407_865_107, 4_275_557_289],
    [4_289_127_078, 223_903_967],
    [2_874_546_829, 3_191_194_855],
    [3_876_952_381, 1_848_238_164],
    [1_434_517_580, 4_048_321_058],
    [4_163_031_206, 1_056_368_897],
    [2_196_741_986, 3_690_673_207],
    [3_441_884_449, 2_569_080_674],
    [617_165_468, 4_250_394_200],
    [4_246_527_332, 643_233_779],
    [2_547_913_306, 3_457_583_240],
    [3_677_124_776, 2_219_346_178],
    [1_030_805_132, 4_169_434_596],
    [4_039_442_815, 1_459_330_606],
    [1_824_414_839, 3_888_219_974],
    [3_173_496_894, 2_894_073_520],
    [197_582_163, 4_290_420_185],
    [4_293_330_151, 118_576_083],
    [2_951_996_911, 3_119_688_816],
    [3_921_142_750, 1_752_536_335],
    [1_533_436_302, 4_011_896_955],
    [4_187_701_970, 953_884_839],
    [2_286_654_023, 3_635_650_898],
    [3_503_896_214, 2_483_838_842],
    [721_289_485, 4_233_968_062],
    [4_261_034_104, 538_825_051],
    [2_631_999_263, 3_394_012_957],
    [3_730_482_776, 2_128_436_593],
    [1_132_817_720, 4_142_881_616],
    [4_074_039_976, 1_359_758_194],
    [1_919_287_054, 3_842_275_534],
    [3_243_565_216, 2_815_320_366],
    [302_814_837, 4_284_279_082],
    [4_282_340_394, 329_096_979],
    [2_795_365_227, 3_260_778_637],
    [3_830_426_680, 1_942_826_684],
    [1_334_734_758, 4_082_306_603],
    [4_135_852_789, 1_158_216_639],
    [2_105_506_713, 3_743_472_393],
    [3_377_799_422, 2_652_774_988],
    [512_669_694, 4_264_260_060],
    [4_229_462_610, 747_255_046],
    [2_462_292_582, 3_519_070_803],
    [3_621_551_813, 2_308_918_911],
    [928_171_626, 4_193_476_065],
    [4_002_412_444, 1_558_023_973],
    [1_728_443_664, 3_931_822_297],
    [3_101_516_976, 2_971_083_391],
    [92_230_472, 4_293_976_900],
    [4_294_461_982, 65_881_389],
    [2_990_058_012, 3_083_228_366],
    [3_942_353_812, 1_704_285_919],
    [1_582_552_984, 3_992_777_245],
    [4_199_092_278, 902_423_468],
    [2_331_096_871, 3_607_316_378],
    [3_534_112_901, 2_440_653_617],
    [773_192_474, 4_224_797_921],
    [4_267_325_469, 486_495_035],
    [2_673_450_838, 3_361_458_715],
    [3_756_321_069, 2_082_497_563],
    [1_183_571_952, 4_128_668_249],
    [4_090_419_533, 1_309_661_069],
    [1_966_293_167, 3_818_433_613],
    [3_277_869_293, 2_775_304_843],
    [355_366_730, 4_280_240_479],
    [4_286_056_468, 276_521_294],
    [2_835_169_511, 3_226_229_675],
    [3_853_979_728, 1_895_675_165],
    [1_384_730_436, 4_065_619_964],
    [4_149_754_467, 1_107_376_152],
    [2_151_286_337, 3_717_352_710],
    [3_410_098_710, 2_611_124_444],
    [564_960_121, 4_257_647_723],
    [4_238_314_108, 695_296_767],
    [2_505_291_588, 3_488_589_706],
    [3_649_613_104, 2_264_303_042],
    [979_562_138, 4_181_770_210],
    [4_021_230_421, 1_508_790_899],
    [1_776_563_023, 3_910_315_575],
    [3_137_743_202, 2_932_799_290],
    [144_917_230, 4_292_521_761],
    [4_291_551_760, 171_252_920],
    [2_913_491_250, 3_155_679_453],
    [3_899_341_179, 1_800_522_825],
    [1_484_088_690, 4_030_412_489],
    [4_175_681_009, 1_005_202_558],
    [2_241_866_812, 3_663_437_903],
    [3_473_151_854, 2_526_650_010],
    [669_277_872, 4_242_500_584],
    [4_254_101_044, 591_073_921],
    [2_590_151_318, 3_426_056_074],
    [3_704_082_687, 2_174_055_087],
    [1_081_892_891, 4_156_471_081],
    [4_057_046_884, 1_409_650_544],
    [1_871_991_904, 3_865_538_822],
    [3_208_772_670, 2_854_911_913],
    [250_217_341, 4_287_672_487],
    [4_277_979_416, 381_623_102],
    [2_755_139_971, 3_294_836_538],
    [3_806_296_784, 1_989_685_620],
    [1_284_538_073, 4_098_378_461],
    [4_121_328_267, 1_208_882_703],
    [2_059_410_008, 3_769_028_322],
    [3_344_991_450, 2_694_026_034],
    [460_302_060, 4_270_230_215],
    [4_219_974_170, 799_100_792],
    [2_418_922_764, 3_549_021_941],
    [3_592_945_130, 2_353_187_066],
    [876_641_334, 4_204_550_397],
    [3_982_991_719, 1_607_022_414],
    [1_680_064_008, 3_952_736_900],
    [3_064_823_674, 3_008_920_059],
    [39_529_826, 4_294_785_381],
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hash::sha2;

    #[test]
    fn compacted_fxp_root_table_matches_exact_roots() {
        let mut hasher = sha2::Sha256::EMPTY;
        for level in 1_u32..=9 {
            let blocks = 1_usize << level;
            let half_blocks = blocks >> 1_u32;
            for block in 0..half_blocks {
                let root = gm_fxp_root(blocks, block);
                hasher.update(&root.re.0.to_le_bytes());
                hasher.update(&root.im.0.to_le_bytes());
                if (block & 1) == 1 {
                    let even = gm_fxp_root(blocks, block - 1);
                    assert_eq!(root.re.0, even.im.0.wrapping_neg());
                    assert_eq!(root.im.0, even.re.0);
                }
            }
        }
        let pi4 = gm_fxp_root(2, 0);
        assert_eq!(pi4.re.0, pi4.im.0);

        let mut digest = [0_u8; sha2::SHA256_DIGEST_BYTES];
        hasher.finalize(&mut digest);
        let expected: [u8; sha2::SHA256_DIGEST_BYTES] = [
            0xD3, 0xB6, 0x52, 0x41, 0xDC, 0xCE, 0x1A, 0xDA, 0xD0, 0xEB, 0x39, 0x78, 0xA2, 0xB4,
            0xC7, 0xA5, 0x77, 0x37, 0x8C, 0x0E, 0xD6, 0xAE, 0x0D, 0x6B, 0xF7, 0x3F, 0x5C, 0xB1,
            0x18, 0x7B, 0x40, 0xB8,
        ];
        assert_eq!(digest, expected);
    }
}
