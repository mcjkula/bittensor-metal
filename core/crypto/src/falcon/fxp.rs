//! 32.32 signed fixed-point arithmetic (`Fxr`, `Fxc`) and fixed-point FFT for Falcon keygen.

use core::fmt;

use zeroize::Zeroize;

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
    fn zeroize(&mut self) {
        self.0.zeroize();
    }
}

impl fmt::Debug for Fxr {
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

/// Extracts the low 32 bits of a `u64`.
#[inline]
const fn low_u32(value: u64) -> u32 {
    let [b0, b1, b2, b3, ..] = value.to_le_bytes();
    u32::from_le_bytes([b0, b1, b2, b3])
}

/// Extracts the low signed 32-bit integer of an `i64`.
#[inline]
const fn low_i32(value: i64) -> i32 {
    let [b0, b1, b2, b3, ..] = value.to_le_bytes();
    i32::from_le_bytes([b0, b1, b2, b3])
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
        low_i32(biased.cast_signed() >> 32)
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

    /// Constant-time 32.32 fixed-point multiplication using 32-bit limb products.
    #[inline]
    pub(crate) fn mul(self, other: Self) -> Self {
        let left_low = u64::from(low_u32(self.0));
        let left_high = i64::from(low_u32(self.0 >> 32).cast_signed());
        let right_low = u64::from(low_u32(other.0));
        let right_high = i64::from(low_u32(other.0 >> 32).cast_signed());
        let z0 = left_low.wrapping_mul(right_low) >> 32_u32;
        let z1 = left_low.cast_signed().wrapping_mul(right_high).cast_unsigned();
        let z2 = left_high.wrapping_mul(right_low.cast_signed()).cast_unsigned();
        let high_prod = low_i32(left_high).wrapping_mul(low_i32(right_high));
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
            let ge_bit =
                (numer.wrapping_sub(abs_y).cast_signed() >> 63).wrapping_add(1).cast_unsigned();
            quot |= ge_bit.wrapping_shl(bit);
            numer = numer.wrapping_sub(abs_y & ge_bit.wrapping_neg());
            numer <<= 1_u32;
            numer |= abs_x.wrapping_shr(bit.wrapping_sub(DIV_UPPER_STOP)) & 1;
        }
        // Bound: `bit` counts down from 33 to 0 (33 iterations).
        while bit > 0 {
            bit = bit.wrapping_sub(1);
            let ge_bit =
                (numer.wrapping_sub(abs_y).cast_signed() >> 63).wrapping_add(1).cast_unsigned();
            quot |= ge_bit.wrapping_shl(bit);
            numer = numer.wrapping_sub(abs_y & ge_bit.wrapping_neg());
            numer <<= 1_u32;
        }
        let round_bit =
            (numer.wrapping_sub(abs_y).cast_signed() >> 63).wrapping_add(1).cast_unsigned();
        quot = quot.wrapping_add(round_bit);
        let sign = sign_x ^ sign_y;
        Self((quot ^ sign).wrapping_sub(sign))
    }
}

impl Fxc {
    /// Adds `self` and `other`.
    #[inline]
    pub(crate) const fn add(self, other: Self) -> Self {
        Self { re: self.re.add(other.re), im: self.im.add(other.im) }
    }

    /// Subtracts `other` from `self`.
    #[inline]
    pub(crate) const fn sub(self, other: Self) -> Self {
        Self { re: self.re.sub(other.re), im: self.im.sub(other.im) }
    }

    /// Halves both parts.
    #[inline]
    pub(crate) const fn half(self) -> Self {
        Self { re: self.re.half(), im: self.im.half() }
    }

    /// Complex conjugate.
    #[inline]
    pub(crate) const fn conj(self) -> Self {
        Self { re: self.re, im: self.im.neg() }
    }

    /// Karatsuba complex multiplication matching `fn-dsa-kgen 0.3.0` bit-for-bit.
    #[inline]
    pub(crate) fn mul(self, other: Self) -> Self {
        let z0 = self.re.mul(other.re);
        let z1 = self.im.mul(other.im);
        let z2 = self.re.add(self.im).mul(other.re.add(other.im));
        Self { re: z0.sub(z1), im: z2.sub(z0.add(z1)) }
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
        let half_blocks = blocks >> 1_u32;
        let half_span = span >> 1_u32;
        for block in 0..half_blocks {
            let root = GM_FXP
                .get(blocks.wrapping_add(block))
                .copied()
                .unwrap_or(Fxc { re: Fxr::ZERO, im: Fxr::ZERO });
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
        span = half_span;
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
        let half_blocks = blocks >> 1_u32;
        let span = half_span.wrapping_shl(1);
        for block in 0..half_blocks {
            let root = GM_FXP
                .get(blocks.wrapping_add(block))
                .copied()
                .unwrap_or(Fxc { re: Fxr::ZERO, im: Fxr::ZERO })
                .conj();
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
        half_span = span;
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

/// Fixed-point FFT twiddle table matching `fn-dsa-kgen 0.3.0`.
static GM_FXP: [Fxc; 1024] = [
    Fxc { re: Fxr(4_294_967_296), im: Fxr(0) },
    Fxc { re: Fxr(0), im: Fxr(4_294_967_296) },
    Fxc { re: Fxr(3_037_000_500), im: Fxr(3_037_000_500) },
    Fxc { re: Fxr(18_446_744_070_672_551_116), im: Fxr(3_037_000_500) },
    Fxc { re: Fxr(3_968_032_378), im: Fxr(1_643_612_827) },
    Fxc { re: Fxr(18_446_744_072_065_938_789), im: Fxr(3_968_032_378) },
    Fxc { re: Fxr(1_643_612_827), im: Fxr(3_968_032_378) },
    Fxc { re: Fxr(18_446_744_069_741_519_238), im: Fxr(1_643_612_827) },
    Fxc { re: Fxr(4_212_440_704), im: Fxr(837_906_553) },
    Fxc { re: Fxr(18_446_744_072_871_645_063), im: Fxr(4_212_440_704) },
    Fxc { re: Fxr(2_386_155_981), im: Fxr(3_571_134_792) },
    Fxc { re: Fxr(18_446_744_070_138_416_824), im: Fxr(2_386_155_981) },
    Fxc { re: Fxr(3_571_134_792), im: Fxr(2_386_155_981) },
    Fxc { re: Fxr(18_446_744_071_323_395_635), im: Fxr(3_571_134_792) },
    Fxc { re: Fxr(837_906_553), im: Fxr(4_212_440_704) },
    Fxc { re: Fxr(18_446_744_069_497_110_912), im: Fxr(837_906_553) },
    Fxc { re: Fxr(4_274_285_855), im: Fxr(420_980_412) },
    Fxc { re: Fxr(18_446_744_073_288_571_204), im: Fxr(4_274_285_855) },
    Fxc { re: Fxr(2_724_698_408), im: Fxr(3_320_054_617) },
    Fxc { re: Fxr(18_446_744_070_389_496_999), im: Fxr(2_724_698_408) },
    Fxc { re: Fxr(3_787_822_988), im: Fxr(2_024_633_568) },
    Fxc { re: Fxr(18_446_744_071_684_918_048), im: Fxr(3_787_822_988) },
    Fxc { re: Fxr(1_246_763_195), im: Fxr(4_110_027_446) },
    Fxc { re: Fxr(18_446_744_069_599_524_170), im: Fxr(1_246_763_195) },
    Fxc { re: Fxr(4_110_027_446), im: Fxr(1_246_763_195) },
    Fxc { re: Fxr(18_446_744_072_462_788_421), im: Fxr(4_110_027_446) },
    Fxc { re: Fxr(2_024_633_568), im: Fxr(3_787_822_988) },
    Fxc { re: Fxr(18_446_744_069_921_728_628), im: Fxr(2_024_633_568) },
    Fxc { re: Fxr(3_320_054_617), im: Fxr(2_724_698_408) },
    Fxc { re: Fxr(18_446_744_070_984_853_208), im: Fxr(3_320_054_617) },
    Fxc { re: Fxr(420_980_412), im: Fxr(4_274_285_855) },
    Fxc { re: Fxr(18_446_744_069_435_265_761), im: Fxr(420_980_412) },
    Fxc { re: Fxr(4_289_793_820), im: Fxr(210_744_057) },
    Fxc { re: Fxr(18_446_744_073_498_807_559), im: Fxr(4_289_793_820) },
    Fxc { re: Fxr(2_884_323_748), im: Fxr(3_182_360_851) },
    Fxc { re: Fxr(18_446_744_070_527_190_765), im: Fxr(2_884_323_748) },
    Fxc { re: Fxr(3_882_604_450), im: Fxr(1_836_335_144) },
    Fxc { re: Fxr(18_446_744_071_873_216_472), im: Fxr(3_882_604_450) },
    Fxc { re: Fxr(1_446_930_903), im: Fxr(4_043_900_968) },
    Fxc { re: Fxr(18_446_744_069_665_650_648), im: Fxr(1_446_930_903) },
    Fxc { re: Fxr(4_166_252_509), im: Fxr(1_043_591_926) },
    Fxc { re: Fxr(18_446_744_072_665_959_690), im: Fxr(4_166_252_509) },
    Fxc { re: Fxr(2_208_054_473), im: Fxr(3_683_916_329) },
    Fxc { re: Fxr(18_446_744_070_025_635_287), im: Fxr(2_208_054_473) },
    Fxc { re: Fxr(3_449_750_080), im: Fxr(2_558_509_031) },
    Fxc { re: Fxr(18_446_744_071_151_042_585), im: Fxr(3_449_750_080) },
    Fxc { re: Fxr(630_202_589), im: Fxr(4_248_480_760) },
    Fxc { re: Fxr(18_446_744_069_461_070_856), im: Fxr(630_202_589) },
    Fxc { re: Fxr(4_248_480_760), im: Fxr(630_202_589) },
    Fxc { re: Fxr(18_446_744_073_079_349_027), im: Fxr(4_248_480_760) },
    Fxc { re: Fxr(2_558_509_031), im: Fxr(3_449_750_080) },
    Fxc { re: Fxr(18_446_744_070_259_801_536), im: Fxr(2_558_509_031) },
    Fxc { re: Fxr(3_683_916_329), im: Fxr(2_208_054_473) },
    Fxc { re: Fxr(18_446_744_071_501_497_143), im: Fxr(3_683_916_329) },
    Fxc { re: Fxr(1_043_591_926), im: Fxr(4_166_252_509) },
    Fxc { re: Fxr(18_446_744_069_543_299_107), im: Fxr(1_043_591_926) },
    Fxc { re: Fxr(4_043_900_968), im: Fxr(1_446_930_903) },
    Fxc { re: Fxr(18_446_744_072_262_620_713), im: Fxr(4_043_900_968) },
    Fxc { re: Fxr(1_836_335_144), im: Fxr(3_882_604_450) },
    Fxc { re: Fxr(18_446_744_069_826_947_166), im: Fxr(1_836_335_144) },
    Fxc { re: Fxr(3_182_360_851), im: Fxr(2_884_323_748) },
    Fxc { re: Fxr(18_446_744_070_825_227_868), im: Fxr(3_182_360_851) },
    Fxc { re: Fxr(210_744_057), im: Fxr(4_289_793_820) },
    Fxc { re: Fxr(18_446_744_069_419_757_796), im: Fxr(210_744_057) },
    Fxc { re: Fxr(4_293_673_732), im: Fxr(105_403_774) },
    Fxc { re: Fxr(18_446_744_073_604_147_842), im: Fxr(4_293_673_732) },
    Fxc { re: Fxr(2_961_554_089), im: Fxr(3_110_617_535) },
    Fxc { re: Fxr(18_446_744_070_598_934_081), im: Fxr(2_961_554_089) },
    Fxc { re: Fxr(3_926_501_002), im: Fxr(1_740_498_191) },
    Fxc { re: Fxr(18_446_744_071_969_053_425), im: Fxr(3_926_501_002) },
    Fxc { re: Fxr(1_545_737_412), im: Fxr(4_007_173_558) },
    Fxc { re: Fxr(18_446_744_069_702_378_058), im: Fxr(1_545_737_412) },
    Fxc { re: Fxr(4_190_608_739), im: Fxr(941_032_661) },
    Fxc { re: Fxr(18_446_744_072_768_518_955), im: Fxr(4_190_608_739) },
    Fxc { re: Fxr(2_297_797_281), im: Fxr(3_628_618_433) },
    Fxc { re: Fxr(18_446_744_070_080_933_183), im: Fxr(2_297_797_281) },
    Fxc { re: Fxr(3_511_500_034), im: Fxr(2_473_077_351) },
    Fxc { re: Fxr(18_446_744_071_236_474_265), im: Fxr(3_511_500_034) },
    Fxc { re: Fxr(734_275_721), im: Fxr(4_231_735_252) },
    Fxc { re: Fxr(18_446_744_069_477_816_364), im: Fxr(734_275_721) },
    Fxc { re: Fxr(4_262_667_143), im: Fxr(525_749_847) },
    Fxc { re: Fxr(18_446_744_073_183_801_769), im: Fxr(4_262_667_143) },
    Fxc { re: Fxr(2_642_399_561), im: Fxr(3_385_922_125) },
    Fxc { re: Fxr(18_446_744_070_323_629_491), im: Fxr(2_642_399_561) },
    Fxc { re: Fxr(3_736_995_171), im: Fxr(2_116_981_616) },
    Fxc { re: Fxr(18_446_744_071_592_570_000), im: Fxr(3_736_995_171) },
    Fxc { re: Fxr(1_145_522_571), im: Fxr(4_139_386_683) },
    Fxc { re: Fxr(18_446_744_069_570_164_933), im: Fxr(1_145_522_571) },
    Fxc { re: Fxr(4_078_192_482), im: Fxr(1_347_252_816) },
    Fxc { re: Fxr(18_446_744_072_362_298_800), im: Fxr(4_078_192_482) },
    Fxc { re: Fxr(1_931_065_957), im: Fxr(3_836_369_162) },
    Fxc { re: Fxr(18_446_744_069_873_182_454), im: Fxr(1_931_065_957) },
    Fxc { re: Fxr(3_252_187_232), im: Fxr(2_805_355_999) },
    Fxc { re: Fxr(18_446_744_070_904_195_617), im: Fxr(3_252_187_232) },
    Fxc { re: Fxr(315_957_395), im: Fxr(4_283_329_896) },
    Fxc { re: Fxr(18_446_744_069_426_221_720), im: Fxr(315_957_395) },
    Fxc { re: Fxr(4_283_329_896), im: Fxr(315_957_395) },
    Fxc { re: Fxr(18_446_744_073_393_594_221), im: Fxr(4_283_329_896) },
    Fxc { re: Fxr(2_805_355_999), im: Fxr(3_252_187_232) },
    Fxc { re: Fxr(18_446_744_070_457_364_384), im: Fxr(2_805_355_999) },
    Fxc { re: Fxr(3_836_369_162), im: Fxr(1_931_065_957) },
    Fxc { re: Fxr(18_446_744_071_778_485_659), im: Fxr(3_836_369_162) },
    Fxc { re: Fxr(1_347_252_816), im: Fxr(4_078_192_482) },
    Fxc { re: Fxr(18_446_744_069_631_359_134), im: Fxr(1_347_252_816) },
    Fxc { re: Fxr(4_139_386_683), im: Fxr(1_145_522_571) },
    Fxc { re: Fxr(18_446_744_072_564_029_045), im: Fxr(4_139_386_683) },
    Fxc { re: Fxr(2_116_981_616), im: Fxr(3_736_995_171) },
    Fxc { re: Fxr(18_446_744_069_972_556_445), im: Fxr(2_116_981_616) },
    Fxc { re: Fxr(3_385_922_125), im: Fxr(2_642_399_561) },
    Fxc { re: Fxr(18_446_744_071_067_152_055), im: Fxr(3_385_922_125) },
    Fxc { re: Fxr(525_749_847), im: Fxr(4_262_667_143) },
    Fxc { re: Fxr(18_446_744_069_446_884_473), im: Fxr(525_749_847) },
    Fxc { re: Fxr(4_231_735_252), im: Fxr(734_275_721) },
    Fxc { re: Fxr(18_446_744_072_975_275_895), im: Fxr(4_231_735_252) },
    Fxc { re: Fxr(2_473_077_351), im: Fxr(3_511_500_034) },
    Fxc { re: Fxr(18_446_744_070_198_051_582), im: Fxr(2_473_077_351) },
    Fxc { re: Fxr(3_628_618_433), im: Fxr(2_297_797_281) },
    Fxc { re: Fxr(18_446_744_071_411_754_335), im: Fxr(3_628_618_433) },
    Fxc { re: Fxr(941_032_661), im: Fxr(4_190_608_739) },
    Fxc { re: Fxr(18_446_744_069_518_942_877), im: Fxr(941_032_661) },
    Fxc { re: Fxr(4_007_173_558), im: Fxr(1_545_737_412) },
    Fxc { re: Fxr(18_446_744_072_163_814_204), im: Fxr(4_007_173_558) },
    Fxc { re: Fxr(1_740_498_191), im: Fxr(3_926_501_002) },
    Fxc { re: Fxr(18_446_744_069_783_050_614), im: Fxr(1_740_498_191) },
    Fxc { re: Fxr(3_110_617_535), im: Fxr(2_961_554_089) },
    Fxc { re: Fxr(18_446_744_070_747_997_527), im: Fxr(3_110_617_535) },
    Fxc { re: Fxr(105_403_774), im: Fxr(4_293_673_732) },
    Fxc { re: Fxr(18_446_744_069_415_877_884), im: Fxr(105_403_774) },
    Fxc { re: Fxr(4_294_643_893), im: Fxr(52_705_856) },
    Fxc { re: Fxr(18_446_744_073_656_845_760), im: Fxr(4_294_643_893) },
    Fxc { re: Fxr(2_999_503_152), im: Fxr(3_074_040_487) },
    Fxc { re: Fxr(18_446_744_070_635_511_129), im: Fxr(2_999_503_152) },
    Fxc { re: Fxr(3_947_563_934), im: Fxr(1_692_182_927) },
    Fxc { re: Fxr(18_446_744_072_017_368_689), im: Fxr(3_947_563_934) },
    Fxc { re: Fxr(1_594_795_204), im: Fxr(3_987_903_250) },
    Fxc { re: Fxr(18_446_744_069_721_648_366), im: Fxr(1_594_795_204) },
    Fxc { re: Fxr(4_201_841_112), im: Fxr(889_536_587) },
    Fxc { re: Fxr(18_446_744_072_820_015_029), im: Fxr(4_201_841_112) },
    Fxc { re: Fxr(2_342_152_991), im: Fxr(3_600_147_697) },
    Fxc { re: Fxr(18_446_744_070_109_403_919), im: Fxr(2_342_152_991) },
    Fxc { re: Fxr(3_541_584_088), im: Fxr(2_429_799_626) },
    Fxc { re: Fxr(18_446_744_071_279_751_990), im: Fxr(3_541_584_088) },
    Fxc { re: Fxr(786_150_333), im: Fxr(4_222_405_917) },
    Fxc { re: Fxr(18_446_744_069_487_145_699), im: Fxr(786_150_333) },
    Fxc { re: Fxr(4_268_797_931), im: Fxr(473_400_776) },
    Fxc { re: Fxr(18_446_744_073_236_150_840), im: Fxr(4_268_797_931) },
    Fxc { re: Fxr(2_683_751_066), im: Fxr(3_353_240_863) },
    Fxc { re: Fxr(18_446_744_070_356_310_753), im: Fxr(2_683_751_066) },
    Fxc { re: Fxr(3_762_692_404), im: Fxr(2_070_963_532) },
    Fxc { re: Fxr(18_446_744_071_638_588_084), im: Fxr(3_762_692_404) },
    Fxc { re: Fxr(1_196_232_957), im: Fxr(4_125_017_671) },
    Fxc { re: Fxr(18_446_744_069_584_533_945), im: Fxr(1_196_232_957) },
    Fxc { re: Fxr(4_094_418_266), im: Fxr(1_297_105_676) },
    Fxc { re: Fxr(18_446_744_072_412_445_940), im: Fxr(4_094_418_266) },
    Fxc { re: Fxr(1_977_998_702), im: Fxr(3_812_383_140) },
    Fxc { re: Fxr(18_446_744_069_897_168_476), im: Fxr(1_977_998_702) },
    Fxc { re: Fxr(3_286_368_382), im: Fxr(2_765_235_421) },
    Fxc { re: Fxr(18_446_744_070_944_316_195), im: Fxr(3_286_368_382) },
    Fxc { re: Fxr(368_496_651), im: Fxr(4_279_130_086) },
    Fxc { re: Fxr(18_446_744_069_430_421_530), im: Fxr(368_496_651) },
    Fxc { re: Fxr(4_286_884_652), im: Fxr(263_370_557) },
    Fxc { re: Fxr(18_446_744_073_446_181_059), im: Fxr(4_286_884_652) },
    Fxc { re: Fxr(2_845_054_101), im: Fxr(3_217_516_315) },
    Fxc { re: Fxr(18_446_744_070_492_035_301), im: Fxr(2_845_054_101) },
    Fxc { re: Fxr(3_859_777_440), im: Fxr(1_883_842_400) },
    Fxc { re: Fxr(18_446_744_071_825_709_216), im: Fxr(3_859_777_440) },
    Fxc { re: Fxr(1_397_197_066), im: Fxr(4_061_352_537) },
    Fxc { re: Fxr(18_446_744_069_648_199_079), im: Fxr(1_397_197_066) },
    Fxc { re: Fxr(4_153_132_319), im: Fxr(1_094_639_673) },
    Fxc { re: Fxr(18_446_744_072_614_911_943), im: Fxr(4_153_132_319) },
    Fxc { re: Fxr(2_162_680_890), im: Fxr(3_710_735_162) },
    Fxc { re: Fxr(18_446_744_069_998_816_454), im: Fxr(2_162_680_890) },
    Fxc { re: Fxr(3_418_093_478), im: Fxr(2_600_650_120) },
    Fxc { re: Fxr(18_446_744_071_108_901_496), im: Fxr(3_418_093_478) },
    Fxc { re: Fxr(578_019_742), im: Fxr(4_255_894_413) },
    Fxc { re: Fxr(18_446_744_069_453_657_203), im: Fxr(578_019_742) },
    Fxc { re: Fxr(4_240_427_302), im: Fxr(682_290_530) },
    Fxc { re: Fxr(18_446_744_073_027_261_086), im: Fxr(4_240_427_302) },
    Fxc { re: Fxr(2_515_982_640), im: Fxr(3_480_887_161) },
    Fxc { re: Fxr(18_446_744_070_228_664_455), im: Fxr(2_515_982_640) },
    Fxc { re: Fxr(3_656_542_712), im: Fxr(2_253_095_531) },
    Fxc { re: Fxr(18_446_744_071_456_456_085), im: Fxr(3_656_542_712) },
    Fxc { re: Fxr(992_387_019), im: Fxr(4_178_745_276) },
    Fxc { re: Fxr(18_446_744_069_530_806_340), im: Fxr(992_387_019) },
    Fxc { re: Fxr(4_025_840_401), im: Fxr(1_496_446_837) },
    Fxc { re: Fxr(18_446_744_072_213_104_779), im: Fxr(4_025_840_401) },
    Fxc { re: Fxr(1_788_551_342), im: Fxr(3_904_846_754) },
    Fxc { re: Fxr(18_446_744_069_804_704_862), im: Fxr(1_788_551_342) },
    Fxc { re: Fxr(3_146_726_136), im: Fxr(2_923_159_027) },
    Fxc { re: Fxr(18_446_744_070_786_392_589), im: Fxr(3_146_726_136) },
    Fxc { re: Fxr(158_085_819), im: Fxr(4_292_056_960) },
    Fxc { re: Fxr(18_446_744_069_417_494_656), im: Fxr(158_085_819) },
    Fxc { re: Fxr(4_292_056_960), im: Fxr(158_085_819) },
    Fxc { re: Fxr(18_446_744_073_551_465_797), im: Fxr(4_292_056_960) },
    Fxc { re: Fxr(2_923_159_027), im: Fxr(3_146_726_136) },
    Fxc { re: Fxr(18_446_744_070_562_825_480), im: Fxr(2_923_159_027) },
    Fxc { re: Fxr(3_904_846_754), im: Fxr(1_788_551_342) },
    Fxc { re: Fxr(18_446_744_071_921_000_274), im: Fxr(3_904_846_754) },
    Fxc { re: Fxr(1_496_446_837), im: Fxr(4_025_840_401) },
    Fxc { re: Fxr(18_446_744_069_683_711_215), im: Fxr(1_496_446_837) },
    Fxc { re: Fxr(4_178_745_276), im: Fxr(992_387_019) },
    Fxc { re: Fxr(18_446_744_072_717_164_597), im: Fxr(4_178_745_276) },
    Fxc { re: Fxr(2_253_095_531), im: Fxr(3_656_542_712) },
    Fxc { re: Fxr(18_446_744_070_053_008_904), im: Fxr(2_253_095_531) },
    Fxc { re: Fxr(3_480_887_161), im: Fxr(2_515_982_640) },
    Fxc { re: Fxr(18_446_744_071_193_568_976), im: Fxr(3_480_887_161) },
    Fxc { re: Fxr(682_290_530), im: Fxr(4_240_427_302) },
    Fxc { re: Fxr(18_446_744_069_469_124_314), im: Fxr(682_290_530) },
    Fxc { re: Fxr(4_255_894_413), im: Fxr(578_019_742) },
    Fxc { re: Fxr(18_446_744_073_131_531_874), im: Fxr(4_255_894_413) },
    Fxc { re: Fxr(2_600_650_120), im: Fxr(3_418_093_478) },
    Fxc { re: Fxr(18_446_744_070_291_458_138), im: Fxr(2_600_650_120) },
    Fxc { re: Fxr(3_710_735_162), im: Fxr(2_162_680_890) },
    Fxc { re: Fxr(18_446_744_071_546_870_726), im: Fxr(3_710_735_162) },
    Fxc { re: Fxr(1_094_639_673), im: Fxr(4_153_132_319) },
    Fxc { re: Fxr(18_446_744_069_556_419_297), im: Fxr(1_094_639_673) },
    Fxc { re: Fxr(4_061_352_537), im: Fxr(1_397_197_066) },
    Fxc { re: Fxr(18_446_744_072_312_354_550), im: Fxr(4_061_352_537) },
    Fxc { re: Fxr(1_883_842_400), im: Fxr(3_859_777_440) },
    Fxc { re: Fxr(18_446_744_069_849_774_176), im: Fxr(1_883_842_400) },
    Fxc { re: Fxr(3_217_516_315), im: Fxr(2_845_054_101) },
    Fxc { re: Fxr(18_446_744_070_864_497_515), im: Fxr(3_217_516_315) },
    Fxc { re: Fxr(263_370_557), im: Fxr(4_286_884_652) },
    Fxc { re: Fxr(18_446_744_069_422_666_964), im: Fxr(263_370_557) },
    Fxc { re: Fxr(4_279_130_086), im: Fxr(368_496_651) },
    Fxc { re: Fxr(18_446_744_073_341_054_965), im: Fxr(4_279_130_086) },
    Fxc { re: Fxr(2_765_235_421), im: Fxr(3_286_368_382) },
    Fxc { re: Fxr(18_446_744_070_423_183_234), im: Fxr(2_765_235_421) },
    Fxc { re: Fxr(3_812_383_140), im: Fxr(1_977_998_702) },
    Fxc { re: Fxr(18_446_744_071_731_552_914), im: Fxr(3_812_383_140) },
    Fxc { re: Fxr(1_297_105_676), im: Fxr(4_094_418_266) },
    Fxc { re: Fxr(18_446_744_069_615_133_350), im: Fxr(1_297_105_676) },
    Fxc { re: Fxr(4_125_017_671), im: Fxr(1_196_232_957) },
    Fxc { re: Fxr(18_446_744_072_513_318_659), im: Fxr(4_125_017_671) },
    Fxc { re: Fxr(2_070_963_532), im: Fxr(3_762_692_404) },
    Fxc { re: Fxr(18_446_744_069_946_859_212), im: Fxr(2_070_963_532) },
    Fxc { re: Fxr(3_353_240_863), im: Fxr(2_683_751_066) },
    Fxc { re: Fxr(18_446_744_071_025_800_550), im: Fxr(3_353_240_863) },
    Fxc { re: Fxr(473_400_776), im: Fxr(4_268_797_931) },
    Fxc { re: Fxr(18_446_744_069_440_753_685), im: Fxr(473_400_776) },
    Fxc { re: Fxr(4_222_405_917), im: Fxr(786_150_333) },
    Fxc { re: Fxr(18_446_744_072_923_401_283), im: Fxr(4_222_405_917) },
    Fxc { re: Fxr(2_429_799_626), im: Fxr(3_541_584_088) },
    Fxc { re: Fxr(18_446_744_070_167_967_528), im: Fxr(2_429_799_626) },
    Fxc { re: Fxr(3_600_147_697), im: Fxr(2_342_152_991) },
    Fxc { re: Fxr(18_446_744_071_367_398_625), im: Fxr(3_600_147_697) },
    Fxc { re: Fxr(889_536_587), im: Fxr(4_201_841_112) },
    Fxc { re: Fxr(18_446_744_069_507_710_504), im: Fxr(889_536_587) },
    Fxc { re: Fxr(3_987_903_250), im: Fxr(1_594_795_204) },
    Fxc { re: Fxr(18_446_744_072_114_756_412), im: Fxr(3_987_903_250) },
    Fxc { re: Fxr(1_692_182_927), im: Fxr(3_947_563_934) },
    Fxc { re: Fxr(18_446_744_069_761_987_682), im: Fxr(1_692_182_927) },
    Fxc { re: Fxr(3_074_040_487), im: Fxr(2_999_503_152) },
    Fxc { re: Fxr(18_446_744_070_710_048_464), im: Fxr(3_074_040_487) },
    Fxc { re: Fxr(52_705_856), im: Fxr(4_294_643_893) },
    Fxc { re: Fxr(18_446_744_069_414_907_723), im: Fxr(52_705_856) },
    Fxc { re: Fxr(4_294_886_444), im: Fxr(26_353_424) },
    Fxc { re: Fxr(18_446_744_073_683_198_192), im: Fxr(4_294_886_444) },
    Fxc { re: Fxr(3_018_308_645), im: Fxr(3_055_578_014) },
    Fxc { re: Fxr(18_446_744_070_653_973_602), im: Fxr(3_018_308_645) },
    Fxc { re: Fxr(3_957_872_662), im: Fxr(1_667_929_275) },
    Fxc { re: Fxr(18_446_744_072_041_622_341), im: Fxr(3_957_872_662) },
    Fxc { re: Fxr(1_619_234_497), im: Fxr(3_978_042_699) },
    Fxc { re: Fxr(18_446_744_069_731_508_917), im: Fxr(1_619_234_497) },
    Fxc { re: Fxr(4_207_220_108), im: Fxr(863_737_830) },
    Fxc { re: Fxr(18_446_744_072_845_813_786), im: Fxr(4_207_220_108) },
    Fxc { re: Fxr(2_364_198_992), im: Fxr(3_585_708_745) },
    Fxc { re: Fxr(18_446_744_070_123_842_871), im: Fxr(2_364_198_992) },
    Fxc { re: Fxr(3_556_426_389), im: Fxr(2_408_023_134) },
    Fxc { re: Fxr(18_446_744_071_301_528_482), im: Fxr(3_556_426_389) },
    Fxc { re: Fxr(812_043_729), im: Fxr(4_217_502_704) },
    Fxc { re: Fxr(18_446_744_069_492_048_912), im: Fxr(812_043_729) },
    Fxc { re: Fxr(4_271_622_305), im: Fxr(447_199_012) },
    Fxc { re: Fxr(18_446_744_073_262_352_604), im: Fxr(4_271_622_305) },
    Fxc { re: Fxr(2_704_275_644), im: Fxr(3_336_710_553) },
    Fxc { re: Fxr(18_446_744_070_372_841_063), im: Fxr(2_704_275_644) },
    Fxc { re: Fxr(3_775_328_765), im: Fxr(2_047_837_100) },
    Fxc { re: Fxr(18_446_744_071_661_714_516), im: Fxr(3_775_328_765) },
    Fxc { re: Fxr(1_221_521_071), im: Fxr(4_117_600_071) },
    Fxc { re: Fxr(18_446_744_069_591_951_545), im: Fxr(1_221_521_071) },
    Fxc { re: Fxr(4_102_300_081), im: Fxr(1_271_958_380) },
    Fxc { re: Fxr(18_446_744_072_437_593_236), im: Fxr(4_102_300_081) },
    Fxc { re: Fxr(2_001_353_810), im: Fxr(3_800_174_601) },
    Fxc { re: Fxr(18_446_744_069_909_377_015), im: Fxr(2_001_353_810) },
    Fxc { re: Fxr(3_303_273_682), im: Fxr(2_745_018_589) },
    Fxc { re: Fxr(18_446_744_070_964_533_027), im: Fxr(3_303_273_682) },
    Fxc { re: Fxr(394_745_962), im: Fxr(4_276_788_480) },
    Fxc { re: Fxr(18_446_744_069_432_763_136), im: Fxr(394_745_962) },
    Fxc { re: Fxr(4_288_419_964), im: Fxr(237_061_769) },
    Fxc { re: Fxr(18_446_744_073_472_489_847), im: Fxr(4_288_419_964) },
    Fxc { re: Fxr(2_864_742_853), im: Fxr(3_199_998_822) },
    Fxc { re: Fxr(18_446_744_070_509_552_794), im: Fxr(2_864_742_853) },
    Fxc { re: Fxr(3_871_263_820), im: Fxr(1_860_123_788) },
    Fxc { re: Fxr(18_446_744_071_849_427_828), im: Fxr(3_871_263_820) },
    Fxc { re: Fxr(1_422_090_755), im: Fxr(4_052_703_044) },
    Fxc { re: Fxr(18_446_744_069_656_848_572), im: Fxr(1_422_090_755) },
    Fxc { re: Fxr(4_159_770_720), im: Fxr(1_069_135_926) },
    Fxc { re: Fxr(18_446_744_072_640_415_690), im: Fxr(4_159_770_720) },
    Fxc { re: Fxr(2_185_408_821), im: Fxr(3_697_395_348) },
    Fxc { re: Fxr(18_446_744_070_012_156_268), im: Fxr(2_185_408_821) },
    Fxc { re: Fxr(3_433_986_423), im: Fxr(2_579_628_136) },
    Fxc { re: Fxr(18_446_744_071_129_923_480), im: Fxr(3_433_986_423) },
    Fxc { re: Fxr(604_122_538), im: Fxr(4_252_267_634) },
    Fxc { re: Fxr(18_446_744_069_457_283_982), im: Fxr(604_122_538) },
    Fxc { re: Fxr(4_244_533_933), im: Fxr(656_258_914) },
    Fxc { re: Fxr(18_446_744_073_053_292_702), im: Fxr(4_244_533_933) },
    Fxc { re: Fxr(2_537_293_599), im: Fxr(3_465_383_855) },
    Fxc { re: Fxr(18_446_744_070_244_167_761), im: Fxr(2_537_293_599) },
    Fxc { re: Fxr(3_670_298_613), im: Fxr(2_230_616_993) },
    Fxc { re: Fxr(18_446_744_071_478_934_623), im: Fxr(3_670_298_613) },
    Fxc { re: Fxr(1_018_008_636), im: Fxr(4_172_577_440) },
    Fxc { re: Fxr(18_446_744_069_536_974_176), im: Fxr(1_018_008_636) },
    Fxc { re: Fxr(4_034_946_641), im: Fxr(1_471_716_574) },
    Fxc { re: Fxr(18_446_744_072_237_835_042), im: Fxr(4_034_946_641) },
    Fxc { re: Fxr(1_812_477_362), im: Fxr(3_893_798_902) },
    Fxc { re: Fxr(18_446_744_069_815_752_714), im: Fxr(1_812_477_362) },
    Fxc { re: Fxr(3_164_603_066), im: Fxr(2_903_796_051) },
    Fxc { re: Fxr(18_446_744_070_805_755_565), im: Fxr(3_164_603_066) },
    Fxc { re: Fxr(184_418_409), im: Fxr(4_291_006_167) },
    Fxc { re: Fxr(18_446_744_069_418_545_449), im: Fxr(184_418_409) },
    Fxc { re: Fxr(4_292_946_160), im: Fxr(131_747_276) },
    Fxc { re: Fxr(18_446_744_073_577_804_340), im: Fxr(4_292_946_160) },
    Fxc { re: Fxr(2_942_411_948), im: Fxr(3_128_730_733) },
    Fxc { re: Fxr(18_446_744_070_580_820_883), im: Fxr(2_942_411_948) },
    Fxc { re: Fxr(3_915_747_591), im: Fxr(1_764_557_983) },
    Fxc { re: Fxr(18_446_744_071_944_993_633), im: Fxr(3_915_747_591) },
    Fxc { re: Fxr(1_521_120_759), im: Fxr(4_016_582_591) },
    Fxc { re: Fxr(18_446_744_069_692_969_025), im: Fxr(1_521_120_759) },
    Fxc { re: Fxr(4_184_755_784), im: Fxr(966_728_038) },
    Fxc { re: Fxr(18_446_744_072_742_823_578), im: Fxr(4_184_755_784) },
    Fxc { re: Fxr(2_275_489_241), im: Fxr(3_642_649_144) },
    Fxc { re: Fxr(18_446_744_070_066_902_472), im: Fxr(2_275_489_241) },
    Fxc { re: Fxr(3_496_259_414), im: Fxr(2_494_576_955) },
    Fxc { re: Fxr(18_446_744_071_214_974_661), im: Fxr(3_496_259_414) },
    Fxc { re: Fxr(708_296_459), im: Fxr(4_236_161_021) },
    Fxc { re: Fxr(18_446_744_069_473_390_595), im: Fxr(708_296_459) },
    Fxc { re: Fxr(4_259_360_959), im: Fxr(551_895_183) },
    Fxc { re: Fxr(18_446_744_073_157_656_433), im: Fxr(4_259_360_959) },
    Fxc { re: Fxr(2_621_574_191), im: Fxr(3_402_071_844) },
    Fxc { re: Fxr(18_446_744_070_307_479_772), im: Fxr(2_621_574_191) },
    Fxc { re: Fxr(3_723_935_269), im: Fxr(2_139_871_536) },
    Fxc { re: Fxr(18_446_744_071_569_680_080), im: Fxr(3_723_935_269) },
    Fxc { re: Fxr(1_120_102_207), im: Fxr(4_146_337_555) },
    Fxc { re: Fxr(18_446_744_069_563_214_061), im: Fxr(1_120_102_207) },
    Fxc { re: Fxr(4_069_849_124), im: Fxr(1_372_250_773) },
    Fxc { re: Fxr(18_446_744_072_337_300_843), im: Fxr(4_069_849_124) },
    Fxc { re: Fxr(1_907_490_086), im: Fxr(3_848_145_741) },
    Fxc { re: Fxr(18_446_744_069_861_405_875), im: Fxr(1_907_490_086) },
    Fxc { re: Fxr(3_234_912_670), im: Fxr(2_825_258_235) },
    Fxc { re: Fxr(18_446_744_070_884_293_381), im: Fxr(3_234_912_670) },
    Fxc { re: Fxr(289_669_429), im: Fxr(4_285_187_942) },
    Fxc { re: Fxr(18_446_744_069_424_363_674), im: Fxr(289_669_429) },
    Fxc { re: Fxr(4_281_310_585), im: Fxr(342_233_465) },
    Fxc { re: Fxr(18_446_744_073_367_318_151), im: Fxr(4_281_310_585) },
    Fxc { re: Fxr(2_785_348_143), im: Fxr(3_269_339_351) },
    Fxc { re: Fxr(18_446_744_070_440_212_265), im: Fxr(2_785_348_143) },
    Fxc { re: Fxr(3_824_448_145), im: Fxr(1_954_569_124) },
    Fxc { re: Fxr(18_446_744_071_754_982_492), im: Fxr(3_824_448_145) },
    Fxc { re: Fxr(1_322_204_136), im: Fxr(4_086_382_299) },
    Fxc { re: Fxr(18_446_744_069_623_169_317), im: Fxr(1_322_204_136) },
    Fxc { re: Fxr(4_132_279_966), im: Fxr(1_170_899_806) },
    Fxc { re: Fxr(18_446_744_072_538_651_810), im: Fxr(4_132_279_966) },
    Fxc { re: Fxr(2_094_011_993), im: Fxr(3_749_914_379) },
    Fxc { re: Fxr(18_446_744_069_959_637_237), im: Fxr(2_094_011_993) },
    Fxc { re: Fxr(3_369_644_927), im: Fxr(2_663_125_446) },
    Fxc { re: Fxr(18_446_744_071_046_426_170), im: Fxr(3_369_644_927) },
    Fxc { re: Fxr(499_584_716), im: Fxr(4_265_812_840) },
    Fxc { re: Fxr(18_446_744_069_443_738_776), im: Fxr(499_584_716) },
    Fxc { re: Fxr(4_227_150_159), im: Fxr(760_227_338) },
    Fxc { re: Fxr(18_446_744_072_949_324_278), im: Fxr(4_227_150_159) },
    Fxc { re: Fxr(2_451_484_637), im: Fxr(3_526_608_449) },
    Fxc { re: Fxr(18_446_744_070_182_943_167), im: Fxr(2_451_484_637) },
    Fxc { re: Fxr(3_614_451_106), im: Fxr(2_320_018_810) },
    Fxc { re: Fxr(18_446_744_071_389_532_806), im: Fxr(3_614_451_106) },
    Fxc { re: Fxr(915_301_854), im: Fxr(4_196_303_920) },
    Fxc { re: Fxr(18_446_744_069_513_247_696), im: Fxr(915_301_854) },
    Fxc { re: Fxr(3_997_613_658), im: Fxr(1_570_295_869) },
    Fxc { re: Fxr(18_446_744_072_139_255_747), im: Fxr(3_997_613_658) },
    Fxc { re: Fxr(1_716_372_869), im: Fxr(3_937_106_583) },
    Fxc { re: Fxr(18_446_744_069_772_445_033), im: Fxr(1_716_372_869) },
    Fxc { re: Fxr(3_092_387_225), im: Fxr(2_980_584_729) },
    Fxc { re: Fxr(18_446_744_070_728_966_887), im: Fxr(3_092_387_225) },
    Fxc { re: Fxr(79_056_303), im: Fxr(4_294_239_650) },
    Fxc { re: Fxr(18_446_744_069_415_311_966), im: Fxr(79_056_303) },
    Fxc { re: Fxr(4_294_239_650), im: Fxr(79_056_303) },
    Fxc { re: Fxr(18_446_744_073_630_495_313), im: Fxr(4_294_239_650) },
    Fxc { re: Fxr(2_980_584_729), im: Fxr(3_092_387_225) },
    Fxc { re: Fxr(18_446_744_070_617_164_391), im: Fxr(2_980_584_729) },
    Fxc { re: Fxr(3_937_106_583), im: Fxr(1_716_372_869) },
    Fxc { re: Fxr(18_446_744_071_993_178_747), im: Fxr(3_937_106_583) },
    Fxc { re: Fxr(1_570_295_869), im: Fxr(3_997_613_658) },
    Fxc { re: Fxr(18_446_744_069_711_937_958), im: Fxr(1_570_295_869) },
    Fxc { re: Fxr(4_196_303_920), im: Fxr(915_301_854) },
    Fxc { re: Fxr(18_446_744_072_794_249_762), im: Fxr(4_196_303_920) },
    Fxc { re: Fxr(2_320_018_810), im: Fxr(3_614_451_106) },
    Fxc { re: Fxr(18_446_744_070_095_100_510), im: Fxr(2_320_018_810) },
    Fxc { re: Fxr(3_526_608_449), im: Fxr(2_451_484_637) },
    Fxc { re: Fxr(18_446_744_071_258_066_979), im: Fxr(3_526_608_449) },
    Fxc { re: Fxr(760_227_338), im: Fxr(4_227_150_159) },
    Fxc { re: Fxr(18_446_744_069_482_401_457), im: Fxr(760_227_338) },
    Fxc { re: Fxr(4_265_812_840), im: Fxr(499_584_716) },
    Fxc { re: Fxr(18_446_744_073_209_966_900), im: Fxr(4_265_812_840) },
    Fxc { re: Fxr(2_663_125_446), im: Fxr(3_369_644_927) },
    Fxc { re: Fxr(18_446_744_070_339_906_689), im: Fxr(2_663_125_446) },
    Fxc { re: Fxr(3_749_914_379), im: Fxr(2_094_011_993) },
    Fxc { re: Fxr(18_446_744_071_615_539_623), im: Fxr(3_749_914_379) },
    Fxc { re: Fxr(1_170_899_806), im: Fxr(4_132_279_966) },
    Fxc { re: Fxr(18_446_744_069_577_271_650), im: Fxr(1_170_899_806) },
    Fxc { re: Fxr(4_086_382_299), im: Fxr(1_322_204_136) },
    Fxc { re: Fxr(18_446_744_072_387_347_480), im: Fxr(4_086_382_299) },
    Fxc { re: Fxr(1_954_569_124), im: Fxr(3_824_448_145) },
    Fxc { re: Fxr(18_446_744_069_885_103_471), im: Fxr(1_954_569_124) },
    Fxc { re: Fxr(3_269_339_351), im: Fxr(2_785_348_143) },
    Fxc { re: Fxr(18_446_744_070_924_203_473), im: Fxr(3_269_339_351) },
    Fxc { re: Fxr(342_233_465), im: Fxr(4_281_310_585) },
    Fxc { re: Fxr(18_446_744_069_428_241_031), im: Fxr(342_233_465) },
    Fxc { re: Fxr(4_285_187_942), im: Fxr(289_669_429) },
    Fxc { re: Fxr(18_446_744_073_419_882_187), im: Fxr(4_285_187_942) },
    Fxc { re: Fxr(2_825_258_235), im: Fxr(3_234_912_670) },
    Fxc { re: Fxr(18_446_744_070_474_638_946), im: Fxr(2_825_258_235) },
    Fxc { re: Fxr(3_848_145_741), im: Fxr(1_907_490_086) },
    Fxc { re: Fxr(18_446_744_071_802_061_530), im: Fxr(3_848_145_741) },
    Fxc { re: Fxr(1_372_250_773), im: Fxr(4_069_849_124) },
    Fxc { re: Fxr(18_446_744_069_639_702_492), im: Fxr(1_372_250_773) },
    Fxc { re: Fxr(4_146_337_555), im: Fxr(1_120_102_207) },
    Fxc { re: Fxr(18_446_744_072_589_449_409), im: Fxr(4_146_337_555) },
    Fxc { re: Fxr(2_139_871_536), im: Fxr(3_723_935_269) },
    Fxc { re: Fxr(18_446_744_069_985_616_347), im: Fxr(2_139_871_536) },
    Fxc { re: Fxr(3_402_071_844), im: Fxr(2_621_574_191) },
    Fxc { re: Fxr(18_446_744_071_087_977_425), im: Fxr(3_402_071_844) },
    Fxc { re: Fxr(551_895_183), im: Fxr(4_259_360_959) },
    Fxc { re: Fxr(18_446_744_069_450_190_657), im: Fxr(551_895_183) },
    Fxc { re: Fxr(4_236_161_021), im: Fxr(708_296_459) },
    Fxc { re: Fxr(18_446_744_073_001_255_157), im: Fxr(4_236_161_021) },
    Fxc { re: Fxr(2_494_576_955), im: Fxr(3_496_259_414) },
    Fxc { re: Fxr(18_446_744_070_213_292_202), im: Fxr(2_494_576_955) },
    Fxc { re: Fxr(3_642_649_144), im: Fxr(2_275_489_241) },
    Fxc { re: Fxr(18_446_744_071_434_062_375), im: Fxr(3_642_649_144) },
    Fxc { re: Fxr(966_728_038), im: Fxr(4_184_755_784) },
    Fxc { re: Fxr(18_446_744_069_524_795_832), im: Fxr(966_728_038) },
    Fxc { re: Fxr(4_016_582_591), im: Fxr(1_521_120_759) },
    Fxc { re: Fxr(18_446_744_072_188_430_857), im: Fxr(4_016_582_591) },
    Fxc { re: Fxr(1_764_557_983), im: Fxr(3_915_747_591) },
    Fxc { re: Fxr(18_446_744_069_793_804_025), im: Fxr(1_764_557_983) },
    Fxc { re: Fxr(3_128_730_733), im: Fxr(2_942_411_948) },
    Fxc { re: Fxr(18_446_744_070_767_139_668), im: Fxr(3_128_730_733) },
    Fxc { re: Fxr(131_747_276), im: Fxr(4_292_946_160) },
    Fxc { re: Fxr(18_446_744_069_416_605_456), im: Fxr(131_747_276) },
    Fxc { re: Fxr(4_291_006_167), im: Fxr(184_418_409) },
    Fxc { re: Fxr(18_446_744_073_525_133_207), im: Fxr(4_291_006_167) },
    Fxc { re: Fxr(2_903_796_051), im: Fxr(3_164_603_066) },
    Fxc { re: Fxr(18_446_744_070_544_948_550), im: Fxr(2_903_796_051) },
    Fxc { re: Fxr(3_893_798_902), im: Fxr(1_812_477_362) },
    Fxc { re: Fxr(18_446_744_071_897_074_254), im: Fxr(3_893_798_902) },
    Fxc { re: Fxr(1_471_716_574), im: Fxr(4_034_946_641) },
    Fxc { re: Fxr(18_446_744_069_674_604_975), im: Fxr(1_471_716_574) },
    Fxc { re: Fxr(4_172_577_440), im: Fxr(1_018_008_636) },
    Fxc { re: Fxr(18_446_744_072_691_542_980), im: Fxr(4_172_577_440) },
    Fxc { re: Fxr(2_230_616_993), im: Fxr(3_670_298_613) },
    Fxc { re: Fxr(18_446_744_070_039_253_003), im: Fxr(2_230_616_993) },
    Fxc { re: Fxr(3_465_383_855), im: Fxr(2_537_293_599) },
    Fxc { re: Fxr(18_446_744_071_172_258_017), im: Fxr(3_465_383_855) },
    Fxc { re: Fxr(656_258_914), im: Fxr(4_244_533_933) },
    Fxc { re: Fxr(18_446_744_069_465_017_683), im: Fxr(656_258_914) },
    Fxc { re: Fxr(4_252_267_634), im: Fxr(604_122_538) },
    Fxc { re: Fxr(18_446_744_073_105_429_078), im: Fxr(4_252_267_634) },
    Fxc { re: Fxr(2_579_628_136), im: Fxr(3_433_986_423) },
    Fxc { re: Fxr(18_446_744_070_275_565_193), im: Fxr(2_579_628_136) },
    Fxc { re: Fxr(3_697_395_348), im: Fxr(2_185_408_821) },
    Fxc { re: Fxr(18_446_744_071_524_142_795), im: Fxr(3_697_395_348) },
    Fxc { re: Fxr(1_069_135_926), im: Fxr(4_159_770_720) },
    Fxc { re: Fxr(18_446_744_069_549_780_896), im: Fxr(1_069_135_926) },
    Fxc { re: Fxr(4_052_703_044), im: Fxr(1_422_090_755) },
    Fxc { re: Fxr(18_446_744_072_287_460_861), im: Fxr(4_052_703_044) },
    Fxc { re: Fxr(1_860_123_788), im: Fxr(3_871_263_820) },
    Fxc { re: Fxr(18_446_744_069_838_287_796), im: Fxr(1_860_123_788) },
    Fxc { re: Fxr(3_199_998_822), im: Fxr(2_864_742_853) },
    Fxc { re: Fxr(18_446_744_070_844_808_763), im: Fxr(3_199_998_822) },
    Fxc { re: Fxr(237_061_769), im: Fxr(4_288_419_964) },
    Fxc { re: Fxr(18_446_744_069_421_131_652), im: Fxr(237_061_769) },
    Fxc { re: Fxr(4_276_788_480), im: Fxr(394_745_962) },
    Fxc { re: Fxr(18_446_744_073_314_805_654), im: Fxr(4_276_788_480) },
    Fxc { re: Fxr(2_745_018_589), im: Fxr(3_303_273_682) },
    Fxc { re: Fxr(18_446_744_070_406_277_934), im: Fxr(2_745_018_589) },
    Fxc { re: Fxr(3_800_174_601), im: Fxr(2_001_353_810) },
    Fxc { re: Fxr(18_446_744_071_708_197_806), im: Fxr(3_800_174_601) },
    Fxc { re: Fxr(1_271_958_380), im: Fxr(4_102_300_081) },
    Fxc { re: Fxr(18_446_744_069_607_251_535), im: Fxr(1_271_958_380) },
    Fxc { re: Fxr(4_117_600_071), im: Fxr(1_221_521_071) },
    Fxc { re: Fxr(18_446_744_072_488_030_545), im: Fxr(4_117_600_071) },
    Fxc { re: Fxr(2_047_837_100), im: Fxr(3_775_328_765) },
    Fxc { re: Fxr(18_446_744_069_934_222_851), im: Fxr(2_047_837_100) },
    Fxc { re: Fxr(3_336_710_553), im: Fxr(2_704_275_644) },
    Fxc { re: Fxr(18_446_744_071_005_275_972), im: Fxr(3_336_710_553) },
    Fxc { re: Fxr(447_199_012), im: Fxr(4_271_622_305) },
    Fxc { re: Fxr(18_446_744_069_437_929_311), im: Fxr(447_199_012) },
    Fxc { re: Fxr(4_217_502_704), im: Fxr(812_043_729) },
    Fxc { re: Fxr(18_446_744_072_897_507_887), im: Fxr(4_217_502_704) },
    Fxc { re: Fxr(2_408_023_134), im: Fxr(3_556_426_389) },
    Fxc { re: Fxr(18_446_744_070_153_125_227), im: Fxr(2_408_023_134) },
    Fxc { re: Fxr(3_585_708_745), im: Fxr(2_364_198_992) },
    Fxc { re: Fxr(18_446_744_071_345_352_624), im: Fxr(3_585_708_745) },
    Fxc { re: Fxr(863_737_830), im: Fxr(4_207_220_108) },
    Fxc { re: Fxr(18_446_744_069_502_331_508), im: Fxr(863_737_830) },
    Fxc { re: Fxr(3_978_042_699), im: Fxr(1_619_234_497) },
    Fxc { re: Fxr(18_446_744_072_090_317_119), im: Fxr(3_978_042_699) },
    Fxc { re: Fxr(1_667_929_275), im: Fxr(3_957_872_662) },
    Fxc { re: Fxr(18_446_744_069_751_678_954), im: Fxr(1_667_929_275) },
    Fxc { re: Fxr(3_055_578_014), im: Fxr(3_018_308_645) },
    Fxc { re: Fxr(18_446_744_070_691_242_971), im: Fxr(3_055_578_014) },
    Fxc { re: Fxr(26_353_424), im: Fxr(4_294_886_444) },
    Fxc { re: Fxr(18_446_744_069_414_665_172), im: Fxr(26_353_424) },
    Fxc { re: Fxr(4_294_947_083), im: Fxr(13_176_774) },
    Fxc { re: Fxr(18_446_744_073_696_374_842), im: Fxr(4_294_947_083) },
    Fxc { re: Fxr(3_027_668_821), im: Fxr(3_046_303_593) },
    Fxc { re: Fxr(18_446_744_070_663_248_023), im: Fxr(3_027_668_821) },
    Fxc { re: Fxr(3_962_971_170), im: Fxr(1_655_778_843) },
    Fxc { re: Fxr(18_446_744_072_053_772_773), im: Fxr(3_962_971_170) },
    Fxc { re: Fxr(1_631_431_340), im: Fxr(3_973_056_236) },
    Fxc { re: Fxr(18_446_744_069_736_495_380), im: Fxr(1_631_431_340) },
    Fxc { re: Fxr(4_209_850_218), im: Fxr(850_826_195) },
    Fxc { re: Fxr(18_446_744_072_858_725_421), im: Fxr(4_209_850_218) },
    Fxc { re: Fxr(2_375_188_665), im: Fxr(3_578_438_609) },
    Fxc { re: Fxr(18_446_744_070_131_113_007), im: Fxr(2_375_188_665) },
    Fxc { re: Fxr(3_563_797_363), im: Fxr(2_397_100_839) },
    Fxc { re: Fxr(18_446_744_071_312_450_777), im: Fxr(3_563_797_363) },
    Fxc { re: Fxr(824_979_024), im: Fxr(4_214_991_540) },
    Fxc { re: Fxr(18_446_744_069_494_560_076), im: Fxr(824_979_024) },
    Fxc { re: Fxr(4_272_974_189), im: Fxr(434_091_755) },
    Fxc { re: Fxr(18_446_744_073_275_459_861), im: Fxr(4_272_974_189) },
    Fxc { re: Fxr(2_714_499_801), im: Fxr(3_328_398_249) },
    Fxc { re: Fxr(18_446_744_070_381_153_367), im: Fxr(2_714_499_801) },
    Fxc { re: Fxr(3_781_593_674), im: Fxr(2_036_244_917) },
    Fxc { re: Fxr(18_446_744_071_673_306_699), im: Fxr(3_781_593_674) },
    Fxc { re: Fxr(1_234_147_941), im: Fxr(4_113_833_119) },
    Fxc { re: Fxr(18_446_744_069_595_718_497), im: Fxr(1_234_147_941) },
    Fxc { re: Fxr(4_106_183_088), im: Fxr(1_259_366_714) },
    Fxc { re: Fxr(18_446_744_072_450_184_902), im: Fxr(4_106_183_088) },
    Fxc { re: Fxr(2_013_003_163), im: Fxr(3_794_016_650) },
    Fxc { re: Fxr(18_446_744_069_915_534_966), im: Fxr(2_013_003_163) },
    Fxc { re: Fxr(3_311_679_735), im: Fxr(2_734_871_369) },
    Fxc { re: Fxr(18_446_744_070_974_680_247), im: Fxr(3_311_679_735) },
    Fxc { re: Fxr(407_865_107), im: Fxr(4_275_557_289) },
    Fxc { re: Fxr(18_446_744_069_433_994_327), im: Fxr(407_865_107) },
    Fxc { re: Fxr(4_289_127_078), im: Fxr(223_903_967) },
    Fxc { re: Fxr(18_446_744_073_485_647_649), im: Fxr(4_289_127_078) },
    Fxc { re: Fxr(2_874_546_829), im: Fxr(3_191_194_855) },
    Fxc { re: Fxr(18_446_744_070_518_356_761), im: Fxr(2_874_546_829) },
    Fxc { re: Fxr(3_876_952_381), im: Fxr(1_848_238_164) },
    Fxc { re: Fxr(18_446_744_071_861_313_452), im: Fxr(3_876_952_381) },
    Fxc { re: Fxr(1_434_517_580), im: Fxr(4_048_321_058) },
    Fxc { re: Fxr(18_446_744_069_661_230_558), im: Fxr(1_434_517_580) },
    Fxc { re: Fxr(4_163_031_206), im: Fxr(1_056_368_897) },
    Fxc { re: Fxr(18_446_744_072_653_182_719), im: Fxr(4_163_031_206) },
    Fxc { re: Fxr(2_196_741_986), im: Fxr(3_690_673_207) },
    Fxc { re: Fxr(18_446_744_070_018_878_409), im: Fxr(2_196_741_986) },
    Fxc { re: Fxr(3_441_884_449), im: Fxr(2_569_080_674) },
    Fxc { re: Fxr(18_446_744_071_140_470_942), im: Fxr(3_441_884_449) },
    Fxc { re: Fxr(617_165_468), im: Fxr(4_250_394_200) },
    Fxc { re: Fxr(18_446_744_069_459_157_416), im: Fxr(617_165_468) },
    Fxc { re: Fxr(4_246_527_332), im: Fxr(643_233_779) },
    Fxc { re: Fxr(18_446_744_073_066_317_837), im: Fxr(4_246_527_332) },
    Fxc { re: Fxr(2_547_913_306), im: Fxr(3_457_583_240) },
    Fxc { re: Fxr(18_446_744_070_251_968_376), im: Fxr(2_547_913_306) },
    Fxc { re: Fxr(3_677_124_776), im: Fxr(2_219_346_178) },
    Fxc { re: Fxr(18_446_744_071_490_205_438), im: Fxr(3_677_124_776) },
    Fxc { re: Fxr(1_030_805_132), im: Fxr(4_169_434_596) },
    Fxc { re: Fxr(18_446_744_069_540_117_020), im: Fxr(1_030_805_132) },
    Fxc { re: Fxr(4_039_442_815), im: Fxr(1_459_330_606) },
    Fxc { re: Fxr(18_446_744_072_250_221_010), im: Fxr(4_039_442_815) },
    Fxc { re: Fxr(1_824_414_839), im: Fxr(3_888_219_974) },
    Fxc { re: Fxr(18_446_744_069_821_331_642), im: Fxr(1_824_414_839) },
    Fxc { re: Fxr(3_173_496_894), im: Fxr(2_894_073_520) },
    Fxc { re: Fxr(18_446_744_070_815_478_096), im: Fxr(3_173_496_894) },
    Fxc { re: Fxr(197_582_163), im: Fxr(4_290_420_185) },
    Fxc { re: Fxr(18_446_744_069_419_131_431), im: Fxr(197_582_163) },
    Fxc { re: Fxr(4_293_330_151), im: Fxr(118_576_083) },
    Fxc { re: Fxr(18_446_744_073_590_975_533), im: Fxr(4_293_330_151) },
    Fxc { re: Fxr(2_951_996_911), im: Fxr(3_119_688_816) },
    Fxc { re: Fxr(18_446_744_070_589_862_800), im: Fxr(2_951_996_911) },
    Fxc { re: Fxr(3_921_142_750), im: Fxr(1_752_536_335) },
    Fxc { re: Fxr(18_446_744_071_957_015_281), im: Fxr(3_921_142_750) },
    Fxc { re: Fxr(1_533_436_302), im: Fxr(4_011_896_955) },
    Fxc { re: Fxr(18_446_744_069_697_654_661), im: Fxr(1_533_436_302) },
    Fxc { re: Fxr(4_187_701_970), im: Fxr(953_884_839) },
    Fxc { re: Fxr(18_446_744_072_755_666_777), im: Fxr(4_187_701_970) },
    Fxc { re: Fxr(2_286_654_023), im: Fxr(3_635_650_898) },
    Fxc { re: Fxr(18_446_744_070_073_900_718), im: Fxr(2_286_654_023) },
    Fxc { re: Fxr(3_503_896_214), im: Fxr(2_483_838_842) },
    Fxc { re: Fxr(18_446_744_071_225_712_774), im: Fxr(3_503_896_214) },
    Fxc { re: Fxr(721_289_485), im: Fxr(4_233_968_062) },
    Fxc { re: Fxr(18_446_744_069_475_583_554), im: Fxr(721_289_485) },
    Fxc { re: Fxr(4_261_034_104), im: Fxr(538_825_051) },
    Fxc { re: Fxr(18_446_744_073_170_726_565), im: Fxr(4_261_034_104) },
    Fxc { re: Fxr(2_631_999_263), im: Fxr(3_394_012_957) },
    Fxc { re: Fxr(18_446_744_070_315_538_659), im: Fxr(2_631_999_263) },
    Fxc { re: Fxr(3_730_482_776), im: Fxr(2_128_436_593) },
    Fxc { re: Fxr(18_446_744_071_581_115_023), im: Fxr(3_730_482_776) },
    Fxc { re: Fxr(1_132_817_720), im: Fxr(4_142_881_616) },
    Fxc { re: Fxr(18_446_744_069_566_670_000), im: Fxr(1_132_817_720) },
    Fxc { re: Fxr(4_074_039_976), im: Fxr(1_359_758_194) },
    Fxc { re: Fxr(18_446_744_072_349_793_422), im: Fxr(4_074_039_976) },
    Fxc { re: Fxr(1_919_287_054), im: Fxr(3_842_275_534) },
    Fxc { re: Fxr(18_446_744_069_867_276_082), im: Fxr(1_919_287_054) },
    Fxc { re: Fxr(3_243_565_216), im: Fxr(2_815_320_366) },
    Fxc { re: Fxr(18_446_744_070_894_231_250), im: Fxr(3_243_565_216) },
    Fxc { re: Fxr(302_814_837), im: Fxr(4_284_279_082) },
    Fxc { re: Fxr(18_446_744_069_425_272_534), im: Fxr(302_814_837) },
    Fxc { re: Fxr(4_282_340_394), im: Fxr(329_096_979) },
    Fxc { re: Fxr(18_446_744_073_380_454_637), im: Fxr(4_282_340_394) },
    Fxc { re: Fxr(2_795_365_227), im: Fxr(3_260_778_637) },
    Fxc { re: Fxr(18_446_744_070_448_772_979), im: Fxr(2_795_365_227) },
    Fxc { re: Fxr(3_830_426_680), im: Fxr(1_942_826_684) },
    Fxc { re: Fxr(18_446_744_071_766_724_932), im: Fxr(3_830_426_680) },
    Fxc { re: Fxr(1_334_734_758), im: Fxr(4_082_306_603) },
    Fxc { re: Fxr(18_446_744_069_627_245_013), im: Fxr(1_334_734_758) },
    Fxc { re: Fxr(4_135_852_789), im: Fxr(1_158_216_639) },
    Fxc { re: Fxr(18_446_744_072_551_334_977), im: Fxr(4_135_852_789) },
    Fxc { re: Fxr(2_105_506_713), im: Fxr(3_743_472_393) },
    Fxc { re: Fxr(18_446_744_069_966_079_223), im: Fxr(2_105_506_713) },
    Fxc { re: Fxr(3_377_799_422), im: Fxr(2_652_774_988) },
    Fxc { re: Fxr(18_446_744_071_056_776_628), im: Fxr(3_377_799_422) },
    Fxc { re: Fxr(512_669_694), im: Fxr(4_264_260_060) },
    Fxc { re: Fxr(18_446_744_069_445_291_556), im: Fxr(512_669_694) },
    Fxc { re: Fxr(4_229_462_610), im: Fxr(747_255_046) },
    Fxc { re: Fxr(18_446_744_072_962_296_570), im: Fxr(4_229_462_610) },
    Fxc { re: Fxr(2_462_292_582), im: Fxr(3_519_070_803) },
    Fxc { re: Fxr(18_446_744_070_190_480_813), im: Fxr(2_462_292_582) },
    Fxc { re: Fxr(3_621_551_813), im: Fxr(2_308_918_911) },
    Fxc { re: Fxr(18_446_744_071_400_632_705), im: Fxr(3_621_551_813) },
    Fxc { re: Fxr(928_171_626), im: Fxr(4_193_476_065) },
    Fxc { re: Fxr(18_446_744_069_516_075_551), im: Fxr(928_171_626) },
    Fxc { re: Fxr(4_002_412_444), im: Fxr(1_558_023_973) },
    Fxc { re: Fxr(18_446_744_072_151_527_643), im: Fxr(4_002_412_444) },
    Fxc { re: Fxr(1_728_443_664), im: Fxr(3_931_822_297) },
    Fxc { re: Fxr(18_446_744_069_777_729_319), im: Fxr(1_728_443_664) },
    Fxc { re: Fxr(3_101_516_976), im: Fxr(2_971_083_391) },
    Fxc { re: Fxr(18_446_744_070_738_468_225), im: Fxr(3_101_516_976) },
    Fxc { re: Fxr(92_230_472), im: Fxr(4_293_976_900) },
    Fxc { re: Fxr(18_446_744_069_415_574_716), im: Fxr(92_230_472) },
    Fxc { re: Fxr(4_294_461_982), im: Fxr(65_881_389) },
    Fxc { re: Fxr(18_446_744_073_643_670_227), im: Fxr(4_294_461_982) },
    Fxc { re: Fxr(2_990_058_012), im: Fxr(3_083_228_366) },
    Fxc { re: Fxr(18_446_744_070_626_323_250), im: Fxr(2_990_058_012) },
    Fxc { re: Fxr(3_942_353_812), im: Fxr(1_704_285_919) },
    Fxc { re: Fxr(18_446_744_072_005_265_697), im: Fxr(3_942_353_812) },
    Fxc { re: Fxr(1_582_552_984), im: Fxr(3_992_777_245) },
    Fxc { re: Fxr(18_446_744_069_716_774_371), im: Fxr(1_582_552_984) },
    Fxc { re: Fxr(4_199_092_278), im: Fxr(902_423_468) },
    Fxc { re: Fxr(18_446_744_072_807_128_148), im: Fxr(4_199_092_278) },
    Fxc { re: Fxr(2_331_096_871), im: Fxr(3_607_316_378) },
    Fxc { re: Fxr(18_446_744_070_102_235_238), im: Fxr(2_331_096_871) },
    Fxc { re: Fxr(3_534_112_901), im: Fxr(2_440_653_617) },
    Fxc { re: Fxr(18_446_744_071_268_897_999), im: Fxr(3_534_112_901) },
    Fxc { re: Fxr(773_192_474), im: Fxr(4_224_797_921) },
    Fxc { re: Fxr(18_446_744_069_484_753_695), im: Fxr(773_192_474) },
    Fxc { re: Fxr(4_267_325_469), im: Fxr(486_495_035) },
    Fxc { re: Fxr(18_446_744_073_223_056_581), im: Fxr(4_267_325_469) },
    Fxc { re: Fxr(2_673_450_838), im: Fxr(3_361_458_715) },
    Fxc { re: Fxr(18_446_744_070_348_092_901), im: Fxr(2_673_450_838) },
    Fxc { re: Fxr(3_756_321_069), im: Fxr(2_082_497_563) },
    Fxc { re: Fxr(18_446_744_071_627_054_053), im: Fxr(3_756_321_069) },
    Fxc { re: Fxr(1_183_571_952), im: Fxr(4_128_668_249) },
    Fxc { re: Fxr(18_446_744_069_580_883_367), im: Fxr(1_183_571_952) },
    Fxc { re: Fxr(4_090_419_533), im: Fxr(1_309_661_069) },
    Fxc { re: Fxr(18_446_744_072_399_890_547), im: Fxr(4_090_419_533) },
    Fxc { re: Fxr(1_966_293_167), im: Fxr(3_818_433_613) },
    Fxc { re: Fxr(18_446_744_069_891_118_003), im: Fxr(1_966_293_167) },
    Fxc { re: Fxr(3_277_869_293), im: Fxr(2_775_304_843) },
    Fxc { re: Fxr(18_446_744_070_934_246_773), im: Fxr(3_277_869_293) },
    Fxc { re: Fxr(355_366_730), im: Fxr(4_280_240_479) },
    Fxc { re: Fxr(18_446_744_069_429_311_137), im: Fxr(355_366_730) },
    Fxc { re: Fxr(4_286_056_468), im: Fxr(276_521_294) },
    Fxc { re: Fxr(18_446_744_073_433_030_322), im: Fxr(4_286_056_468) },
    Fxc { re: Fxr(2_835_169_511), im: Fxr(3_226_229_675) },
    Fxc { re: Fxr(18_446_744_070_483_321_941), im: Fxr(2_835_169_511) },
    Fxc { re: Fxr(3_853_979_728), im: Fxr(1_895_675_165) },
    Fxc { re: Fxr(18_446_744_071_813_876_451), im: Fxr(3_853_979_728) },
    Fxc { re: Fxr(1_384_730_436), im: Fxr(4_065_619_964) },
    Fxc { re: Fxr(18_446_744_069_643_931_652), im: Fxr(1_384_730_436) },
    Fxc { re: Fxr(4_149_754_467), im: Fxr(1_107_376_152) },
    Fxc { re: Fxr(18_446_744_072_602_175_464), im: Fxr(4_149_754_467) },
    Fxc { re: Fxr(2_151_286_337), im: Fxr(3_717_352_710) },
    Fxc { re: Fxr(18_446_744_069_992_198_906), im: Fxr(2_151_286_337) },
    Fxc { re: Fxr(3_410_098_710), im: Fxr(2_611_124_444) },
    Fxc { re: Fxr(18_446_744_071_098_427_172), im: Fxr(3_410_098_710) },
    Fxc { re: Fxr(564_960_121), im: Fxr(4_257_647_723) },
    Fxc { re: Fxr(18_446_744_069_451_903_893), im: Fxr(564_960_121) },
    Fxc { re: Fxr(4_238_314_108), im: Fxr(695_296_767) },
    Fxc { re: Fxr(18_446_744_073_014_254_849), im: Fxr(4_238_314_108) },
    Fxc { re: Fxr(2_505_291_588), im: Fxr(3_488_589_706) },
    Fxc { re: Fxr(18_446_744_070_220_961_910), im: Fxr(2_505_291_588) },
    Fxc { re: Fxr(3_649_613_104), im: Fxr(2_264_303_042) },
    Fxc { re: Fxr(18_446_744_071_445_248_574), im: Fxr(3_649_613_104) },
    Fxc { re: Fxr(979_562_138), im: Fxr(4_181_770_210) },
    Fxc { re: Fxr(18_446_744_069_527_781_406), im: Fxr(979_562_138) },
    Fxc { re: Fxr(4_021_230_421), im: Fxr(1_508_790_899) },
    Fxc { re: Fxr(18_446_744_072_200_760_717), im: Fxr(4_021_230_421) },
    Fxc { re: Fxr(1_776_563_023), im: Fxr(3_910_315_575) },
    Fxc { re: Fxr(18_446_744_069_799_236_041), im: Fxr(1_776_563_023) },
    Fxc { re: Fxr(3_137_743_202), im: Fxr(2_932_799_290) },
    Fxc { re: Fxr(18_446_744_070_776_752_326), im: Fxr(3_137_743_202) },
    Fxc { re: Fxr(144_917_230), im: Fxr(4_292_521_761) },
    Fxc { re: Fxr(18_446_744_069_417_029_855), im: Fxr(144_917_230) },
    Fxc { re: Fxr(4_291_551_760), im: Fxr(171_252_920) },
    Fxc { re: Fxr(18_446_744_073_538_298_696), im: Fxr(4_291_551_760) },
    Fxc { re: Fxr(2_913_491_250), im: Fxr(3_155_679_453) },
    Fxc { re: Fxr(18_446_744_070_553_872_163), im: Fxr(2_913_491_250) },
    Fxc { re: Fxr(3_899_341_179), im: Fxr(1_800_522_825) },
    Fxc { re: Fxr(18_446_744_071_909_028_791), im: Fxr(3_899_341_179) },
    Fxc { re: Fxr(1_484_088_690), im: Fxr(4_030_412_489) },
    Fxc { re: Fxr(18_446_744_069_679_139_127), im: Fxr(1_484_088_690) },
    Fxc { re: Fxr(4_175_681_009), im: Fxr(1_005_202_558) },
    Fxc { re: Fxr(18_446_744_072_704_349_058), im: Fxr(4_175_681_009) },
    Fxc { re: Fxr(2_241_866_812), im: Fxr(3_663_437_903) },
    Fxc { re: Fxr(18_446_744_070_046_113_713), im: Fxr(2_241_866_812) },
    Fxc { re: Fxr(3_473_151_854), im: Fxr(2_526_650_010) },
    Fxc { re: Fxr(18_446_744_071_182_901_606), im: Fxr(3_473_151_854) },
    Fxc { re: Fxr(669_277_872), im: Fxr(4_242_500_584) },
    Fxc { re: Fxr(18_446_744_069_467_051_032), im: Fxr(669_277_872) },
    Fxc { re: Fxr(4_254_101_044), im: Fxr(591_073_921) },
    Fxc { re: Fxr(18_446_744_073_118_477_695), im: Fxr(4_254_101_044) },
    Fxc { re: Fxr(2_590_151_318), im: Fxr(3_426_056_074) },
    Fxc { re: Fxr(18_446_744_070_283_495_542), im: Fxr(2_590_151_318) },
    Fxc { re: Fxr(3_704_082_687), im: Fxr(2_174_055_087) },
    Fxc { re: Fxr(18_446_744_071_535_496_529), im: Fxr(3_704_082_687) },
    Fxc { re: Fxr(1_081_892_891), im: Fxr(4_156_471_081) },
    Fxc { re: Fxr(18_446_744_069_553_080_535), im: Fxr(1_081_892_891) },
    Fxc { re: Fxr(4_057_046_884), im: Fxr(1_409_650_544) },
    Fxc { re: Fxr(18_446_744_072_299_901_072), im: Fxr(4_057_046_884) },
    Fxc { re: Fxr(1_871_991_904), im: Fxr(3_865_538_822) },
    Fxc { re: Fxr(18_446_744_069_844_012_794), im: Fxr(1_871_991_904) },
    Fxc { re: Fxr(3_208_772_670), im: Fxr(2_854_911_913) },
    Fxc { re: Fxr(18_446_744_070_854_639_703), im: Fxr(3_208_772_670) },
    Fxc { re: Fxr(250_217_341), im: Fxr(4_287_672_487) },
    Fxc { re: Fxr(18_446_744_069_421_879_129), im: Fxr(250_217_341) },
    Fxc { re: Fxr(4_277_979_416), im: Fxr(381_623_102) },
    Fxc { re: Fxr(18_446_744_073_327_928_514), im: Fxr(4_277_979_416) },
    Fxc { re: Fxr(2_755_139_971), im: Fxr(3_294_836_538) },
    Fxc { re: Fxr(18_446_744_070_414_715_078), im: Fxr(2_755_139_971) },
    Fxc { re: Fxr(3_806_296_784), im: Fxr(1_989_685_620) },
    Fxc { re: Fxr(18_446_744_071_719_865_996), im: Fxr(3_806_296_784) },
    Fxc { re: Fxr(1_284_538_073), im: Fxr(4_098_378_461) },
    Fxc { re: Fxr(18_446_744_069_611_173_155), im: Fxr(1_284_538_073) },
    Fxc { re: Fxr(4_121_328_267), im: Fxr(1_208_882_703) },
    Fxc { re: Fxr(18_446_744_072_500_668_913), im: Fxr(4_121_328_267) },
    Fxc { re: Fxr(2_059_410_008), im: Fxr(3_769_028_322) },
    Fxc { re: Fxr(18_446_744_069_940_523_294), im: Fxr(2_059_410_008) },
    Fxc { re: Fxr(3_344_991_450), im: Fxr(2_694_026_034) },
    Fxc { re: Fxr(18_446_744_071_015_525_582), im: Fxr(3_344_991_450) },
    Fxc { re: Fxr(460_302_060), im: Fxr(4_270_230_215) },
    Fxc { re: Fxr(18_446_744_069_439_321_401), im: Fxr(460_302_060) },
    Fxc { re: Fxr(4_219_974_170), im: Fxr(799_100_792) },
    Fxc { re: Fxr(18_446_744_072_910_450_824), im: Fxr(4_219_974_170) },
    Fxc { re: Fxr(2_418_922_764), im: Fxr(3_549_021_941) },
    Fxc { re: Fxr(18_446_744_070_160_529_675), im: Fxr(2_418_922_764) },
    Fxc { re: Fxr(3_592_945_130), im: Fxr(2_353_187_066) },
    Fxc { re: Fxr(18_446_744_071_356_364_550), im: Fxr(3_592_945_130) },
    Fxc { re: Fxr(876_641_334), im: Fxr(4_204_550_397) },
    Fxc { re: Fxr(18_446_744_069_505_001_219), im: Fxr(876_641_334) },
    Fxc { re: Fxr(3_982_991_719), im: Fxr(1_607_022_414) },
    Fxc { re: Fxr(18_446_744_072_102_529_202), im: Fxr(3_982_991_719) },
    Fxc { re: Fxr(1_680_064_008), im: Fxr(3_952_736_900) },
    Fxc { re: Fxr(18_446_744_069_756_814_716), im: Fxr(1_680_064_008) },
    Fxc { re: Fxr(3_064_823_674), im: Fxr(3_008_920_059) },
    Fxc { re: Fxr(18_446_744_070_700_631_557), im: Fxr(3_064_823_674) },
    Fxc { re: Fxr(39_529_826), im: Fxr(4_294_785_381) },
    Fxc { re: Fxr(18_446_744_069_414_766_235), im: Fxr(39_529_826) },
    Fxc { re: Fxr(4_294_785_381), im: Fxr(39_529_826) },
    Fxc { re: Fxr(18_446_744_073_670_021_790), im: Fxr(4_294_785_381) },
    Fxc { re: Fxr(3_008_920_059), im: Fxr(3_064_823_674) },
    Fxc { re: Fxr(18_446_744_070_644_727_942), im: Fxr(3_008_920_059) },
    Fxc { re: Fxr(3_952_736_900), im: Fxr(1_680_064_008) },
    Fxc { re: Fxr(18_446_744_072_029_487_608), im: Fxr(3_952_736_900) },
    Fxc { re: Fxr(1_607_022_414), im: Fxr(3_982_991_719) },
    Fxc { re: Fxr(18_446_744_069_726_559_897), im: Fxr(1_607_022_414) },
    Fxc { re: Fxr(4_204_550_397), im: Fxr(876_641_334) },
    Fxc { re: Fxr(18_446_744_072_832_910_282), im: Fxr(4_204_550_397) },
    Fxc { re: Fxr(2_353_187_066), im: Fxr(3_592_945_130) },
    Fxc { re: Fxr(18_446_744_070_116_606_486), im: Fxr(2_353_187_066) },
    Fxc { re: Fxr(3_549_021_941), im: Fxr(2_418_922_764) },
    Fxc { re: Fxr(18_446_744_071_290_628_852), im: Fxr(3_549_021_941) },
    Fxc { re: Fxr(799_100_792), im: Fxr(4_219_974_170) },
    Fxc { re: Fxr(18_446_744_069_489_577_446), im: Fxr(799_100_792) },
    Fxc { re: Fxr(4_270_230_215), im: Fxr(460_302_060) },
    Fxc { re: Fxr(18_446_744_073_249_249_556), im: Fxr(4_270_230_215) },
    Fxc { re: Fxr(2_694_026_034), im: Fxr(3_344_991_450) },
    Fxc { re: Fxr(18_446_744_070_364_560_166), im: Fxr(2_694_026_034) },
    Fxc { re: Fxr(3_769_028_322), im: Fxr(2_059_410_008) },
    Fxc { re: Fxr(18_446_744_071_650_141_608), im: Fxr(3_769_028_322) },
    Fxc { re: Fxr(1_208_882_703), im: Fxr(4_121_328_267) },
    Fxc { re: Fxr(18_446_744_069_588_223_349), im: Fxr(1_208_882_703) },
    Fxc { re: Fxr(4_098_378_461), im: Fxr(1_284_538_073) },
    Fxc { re: Fxr(18_446_744_072_425_013_543), im: Fxr(4_098_378_461) },
    Fxc { re: Fxr(1_989_685_620), im: Fxr(3_806_296_784) },
    Fxc { re: Fxr(18_446_744_069_903_254_832), im: Fxr(1_989_685_620) },
    Fxc { re: Fxr(3_294_836_538), im: Fxr(2_755_139_971) },
    Fxc { re: Fxr(18_446_744_070_954_411_645), im: Fxr(3_294_836_538) },
    Fxc { re: Fxr(381_623_102), im: Fxr(4_277_979_416) },
    Fxc { re: Fxr(18_446_744_069_431_572_200), im: Fxr(381_623_102) },
    Fxc { re: Fxr(4_287_672_487), im: Fxr(250_217_341) },
    Fxc { re: Fxr(18_446_744_073_459_334_275), im: Fxr(4_287_672_487) },
    Fxc { re: Fxr(2_854_911_913), im: Fxr(3_208_772_670) },
    Fxc { re: Fxr(18_446_744_070_500_778_946), im: Fxr(2_854_911_913) },
    Fxc { re: Fxr(3_865_538_822), im: Fxr(1_871_991_904) },
    Fxc { re: Fxr(18_446_744_071_837_559_712), im: Fxr(3_865_538_822) },
    Fxc { re: Fxr(1_409_650_544), im: Fxr(4_057_046_884) },
    Fxc { re: Fxr(18_446_744_069_652_504_732), im: Fxr(1_409_650_544) },
    Fxc { re: Fxr(4_156_471_081), im: Fxr(1_081_892_891) },
    Fxc { re: Fxr(18_446_744_072_627_658_725), im: Fxr(4_156_471_081) },
    Fxc { re: Fxr(2_174_055_087), im: Fxr(3_704_082_687) },
    Fxc { re: Fxr(18_446_744_070_005_468_929), im: Fxr(2_174_055_087) },
    Fxc { re: Fxr(3_426_056_074), im: Fxr(2_590_151_318) },
    Fxc { re: Fxr(18_446_744_071_119_400_298), im: Fxr(3_426_056_074) },
    Fxc { re: Fxr(591_073_921), im: Fxr(4_254_101_044) },
    Fxc { re: Fxr(18_446_744_069_455_450_572), im: Fxr(591_073_921) },
    Fxc { re: Fxr(4_242_500_584), im: Fxr(669_277_872) },
    Fxc { re: Fxr(18_446_744_073_040_273_744), im: Fxr(4_242_500_584) },
    Fxc { re: Fxr(2_526_650_010), im: Fxr(3_473_151_854) },
    Fxc { re: Fxr(18_446_744_070_236_399_762), im: Fxr(2_526_650_010) },
    Fxc { re: Fxr(3_663_437_903), im: Fxr(2_241_866_812) },
    Fxc { re: Fxr(18_446_744_071_467_684_804), im: Fxr(3_663_437_903) },
    Fxc { re: Fxr(1_005_202_558), im: Fxr(4_175_681_009) },
    Fxc { re: Fxr(18_446_744_069_533_870_607), im: Fxr(1_005_202_558) },
    Fxc { re: Fxr(4_030_412_489), im: Fxr(1_484_088_690) },
    Fxc { re: Fxr(18_446_744_072_225_462_926), im: Fxr(4_030_412_489) },
    Fxc { re: Fxr(1_800_522_825), im: Fxr(3_899_341_179) },
    Fxc { re: Fxr(18_446_744_069_810_210_437), im: Fxr(1_800_522_825) },
    Fxc { re: Fxr(3_155_679_453), im: Fxr(2_913_491_250) },
    Fxc { re: Fxr(18_446_744_070_796_060_366), im: Fxr(3_155_679_453) },
    Fxc { re: Fxr(171_252_920), im: Fxr(4_291_551_760) },
    Fxc { re: Fxr(18_446_744_069_417_999_856), im: Fxr(171_252_920) },
    Fxc { re: Fxr(4_292_521_761), im: Fxr(144_917_230) },
    Fxc { re: Fxr(18_446_744_073_564_634_386), im: Fxr(4_292_521_761) },
    Fxc { re: Fxr(2_932_799_290), im: Fxr(3_137_743_202) },
    Fxc { re: Fxr(18_446_744_070_571_808_414), im: Fxr(2_932_799_290) },
    Fxc { re: Fxr(3_910_315_575), im: Fxr(1_776_563_023) },
    Fxc { re: Fxr(18_446_744_071_932_988_593), im: Fxr(3_910_315_575) },
    Fxc { re: Fxr(1_508_790_899), im: Fxr(4_021_230_421) },
    Fxc { re: Fxr(18_446_744_069_688_321_195), im: Fxr(1_508_790_899) },
    Fxc { re: Fxr(4_181_770_210), im: Fxr(979_562_138) },
    Fxc { re: Fxr(18_446_744_072_729_989_478), im: Fxr(4_181_770_210) },
    Fxc { re: Fxr(2_264_303_042), im: Fxr(3_649_613_104) },
    Fxc { re: Fxr(18_446_744_070_059_938_512), im: Fxr(2_264_303_042) },
    Fxc { re: Fxr(3_488_589_706), im: Fxr(2_505_291_588) },
    Fxc { re: Fxr(18_446_744_071_204_260_028), im: Fxr(3_488_589_706) },
    Fxc { re: Fxr(695_296_767), im: Fxr(4_238_314_108) },
    Fxc { re: Fxr(18_446_744_069_471_237_508), im: Fxr(695_296_767) },
    Fxc { re: Fxr(4_257_647_723), im: Fxr(564_960_121) },
    Fxc { re: Fxr(18_446_744_073_144_591_495), im: Fxr(4_257_647_723) },
    Fxc { re: Fxr(2_611_124_444), im: Fxr(3_410_098_710) },
    Fxc { re: Fxr(18_446_744_070_299_452_906), im: Fxr(2_611_124_444) },
    Fxc { re: Fxr(3_717_352_710), im: Fxr(2_151_286_337) },
    Fxc { re: Fxr(18_446_744_071_558_265_279), im: Fxr(3_717_352_710) },
    Fxc { re: Fxr(1_107_376_152), im: Fxr(4_149_754_467) },
    Fxc { re: Fxr(18_446_744_069_559_797_149), im: Fxr(1_107_376_152) },
    Fxc { re: Fxr(4_065_619_964), im: Fxr(1_384_730_436) },
    Fxc { re: Fxr(18_446_744_072_324_821_180), im: Fxr(4_065_619_964) },
    Fxc { re: Fxr(1_895_675_165), im: Fxr(3_853_979_728) },
    Fxc { re: Fxr(18_446_744_069_855_571_888), im: Fxr(1_895_675_165) },
    Fxc { re: Fxr(3_226_229_675), im: Fxr(2_835_169_511) },
    Fxc { re: Fxr(18_446_744_070_874_382_105), im: Fxr(3_226_229_675) },
    Fxc { re: Fxr(276_521_294), im: Fxr(4_286_056_468) },
    Fxc { re: Fxr(18_446_744_069_423_495_148), im: Fxr(276_521_294) },
    Fxc { re: Fxr(4_280_240_479), im: Fxr(355_366_730) },
    Fxc { re: Fxr(18_446_744_073_354_184_886), im: Fxr(4_280_240_479) },
    Fxc { re: Fxr(2_775_304_843), im: Fxr(3_277_869_293) },
    Fxc { re: Fxr(18_446_744_070_431_682_323), im: Fxr(2_775_304_843) },
    Fxc { re: Fxr(3_818_433_613), im: Fxr(1_966_293_167) },
    Fxc { re: Fxr(18_446_744_071_743_258_449), im: Fxr(3_818_433_613) },
    Fxc { re: Fxr(1_309_661_069), im: Fxr(4_090_419_533) },
    Fxc { re: Fxr(18_446_744_069_619_132_083), im: Fxr(1_309_661_069) },
    Fxc { re: Fxr(4_128_668_249), im: Fxr(1_183_571_952) },
    Fxc { re: Fxr(18_446_744_072_525_979_664), im: Fxr(4_128_668_249) },
    Fxc { re: Fxr(2_082_497_563), im: Fxr(3_756_321_069) },
    Fxc { re: Fxr(18_446_744_069_953_230_547), im: Fxr(2_082_497_563) },
    Fxc { re: Fxr(3_361_458_715), im: Fxr(2_673_450_838) },
    Fxc { re: Fxr(18_446_744_071_036_100_778), im: Fxr(3_361_458_715) },
    Fxc { re: Fxr(486_495_035), im: Fxr(4_267_325_469) },
    Fxc { re: Fxr(18_446_744_069_442_226_147), im: Fxr(486_495_035) },
    Fxc { re: Fxr(4_224_797_921), im: Fxr(773_192_474) },
    Fxc { re: Fxr(18_446_744_072_936_359_142), im: Fxr(4_224_797_921) },
    Fxc { re: Fxr(2_440_653_617), im: Fxr(3_534_112_901) },
    Fxc { re: Fxr(18_446_744_070_175_438_715), im: Fxr(2_440_653_617) },
    Fxc { re: Fxr(3_607_316_378), im: Fxr(2_331_096_871) },
    Fxc { re: Fxr(18_446_744_071_378_454_745), im: Fxr(3_607_316_378) },
    Fxc { re: Fxr(902_423_468), im: Fxr(4_199_092_278) },
    Fxc { re: Fxr(18_446_744_069_510_459_338), im: Fxr(902_423_468) },
    Fxc { re: Fxr(3_992_777_245), im: Fxr(1_582_552_984) },
    Fxc { re: Fxr(18_446_744_072_126_998_632), im: Fxr(3_992_777_245) },
    Fxc { re: Fxr(1_704_285_919), im: Fxr(3_942_353_812) },
    Fxc { re: Fxr(18_446_744_069_767_197_804), im: Fxr(1_704_285_919) },
    Fxc { re: Fxr(3_083_228_366), im: Fxr(2_990_058_012) },
    Fxc { re: Fxr(18_446_744_070_719_493_604), im: Fxr(3_083_228_366) },
    Fxc { re: Fxr(65_881_389), im: Fxr(4_294_461_982) },
    Fxc { re: Fxr(18_446_744_069_415_089_634), im: Fxr(65_881_389) },
    Fxc { re: Fxr(4_293_976_900), im: Fxr(92_230_472) },
    Fxc { re: Fxr(18_446_744_073_617_321_144), im: Fxr(4_293_976_900) },
    Fxc { re: Fxr(2_971_083_391), im: Fxr(3_101_516_976) },
    Fxc { re: Fxr(18_446_744_070_608_034_640), im: Fxr(2_971_083_391) },
    Fxc { re: Fxr(3_931_822_297), im: Fxr(1_728_443_664) },
    Fxc { re: Fxr(18_446_744_071_981_107_952), im: Fxr(3_931_822_297) },
    Fxc { re: Fxr(1_558_023_973), im: Fxr(4_002_412_444) },
    Fxc { re: Fxr(18_446_744_069_707_139_172), im: Fxr(1_558_023_973) },
    Fxc { re: Fxr(4_193_476_065), im: Fxr(928_171_626) },
    Fxc { re: Fxr(18_446_744_072_781_379_990), im: Fxr(4_193_476_065) },
    Fxc { re: Fxr(2_308_918_911), im: Fxr(3_621_551_813) },
    Fxc { re: Fxr(18_446_744_070_087_999_803), im: Fxr(2_308_918_911) },
    Fxc { re: Fxr(3_519_070_803), im: Fxr(2_462_292_582) },
    Fxc { re: Fxr(18_446_744_071_247_259_034), im: Fxr(3_519_070_803) },
    Fxc { re: Fxr(747_255_046), im: Fxr(4_229_462_610) },
    Fxc { re: Fxr(18_446_744_069_480_089_006), im: Fxr(747_255_046) },
    Fxc { re: Fxr(4_264_260_060), im: Fxr(512_669_694) },
    Fxc { re: Fxr(18_446_744_073_196_881_922), im: Fxr(4_264_260_060) },
    Fxc { re: Fxr(2_652_774_988), im: Fxr(3_377_799_422) },
    Fxc { re: Fxr(18_446_744_070_331_752_194), im: Fxr(2_652_774_988) },
    Fxc { re: Fxr(3_743_472_393), im: Fxr(2_105_506_713) },
    Fxc { re: Fxr(18_446_744_071_604_044_903), im: Fxr(3_743_472_393) },
    Fxc { re: Fxr(1_158_216_639), im: Fxr(4_135_852_789) },
    Fxc { re: Fxr(18_446_744_069_573_698_827), im: Fxr(1_158_216_639) },
    Fxc { re: Fxr(4_082_306_603), im: Fxr(1_334_734_758) },
    Fxc { re: Fxr(18_446_744_072_374_816_858), im: Fxr(4_082_306_603) },
    Fxc { re: Fxr(1_942_826_684), im: Fxr(3_830_426_680) },
    Fxc { re: Fxr(18_446_744_069_879_124_936), im: Fxr(1_942_826_684) },
    Fxc { re: Fxr(3_260_778_637), im: Fxr(2_795_365_227) },
    Fxc { re: Fxr(18_446_744_070_914_186_389), im: Fxr(3_260_778_637) },
    Fxc { re: Fxr(329_096_979), im: Fxr(4_282_340_394) },
    Fxc { re: Fxr(18_446_744_069_427_211_222), im: Fxr(329_096_979) },
    Fxc { re: Fxr(4_284_279_082), im: Fxr(302_814_837) },
    Fxc { re: Fxr(18_446_744_073_406_736_779), im: Fxr(4_284_279_082) },
    Fxc { re: Fxr(2_815_320_366), im: Fxr(3_243_565_216) },
    Fxc { re: Fxr(18_446_744_070_465_986_400), im: Fxr(2_815_320_366) },
    Fxc { re: Fxr(3_842_275_534), im: Fxr(1_919_287_054) },
    Fxc { re: Fxr(18_446_744_071_790_264_562), im: Fxr(3_842_275_534) },
    Fxc { re: Fxr(1_359_758_194), im: Fxr(4_074_039_976) },
    Fxc { re: Fxr(18_446_744_069_635_511_640), im: Fxr(1_359_758_194) },
    Fxc { re: Fxr(4_142_881_616), im: Fxr(1_132_817_720) },
    Fxc { re: Fxr(18_446_744_072_576_733_896), im: Fxr(4_142_881_616) },
    Fxc { re: Fxr(2_128_436_593), im: Fxr(3_730_482_776) },
    Fxc { re: Fxr(18_446_744_069_979_068_840), im: Fxr(2_128_436_593) },
    Fxc { re: Fxr(3_394_012_957), im: Fxr(2_631_999_263) },
    Fxc { re: Fxr(18_446_744_071_077_552_353), im: Fxr(3_394_012_957) },
    Fxc { re: Fxr(538_825_051), im: Fxr(4_261_034_104) },
    Fxc { re: Fxr(18_446_744_069_448_517_512), im: Fxr(538_825_051) },
    Fxc { re: Fxr(4_233_968_062), im: Fxr(721_289_485) },
    Fxc { re: Fxr(18_446_744_072_988_262_131), im: Fxr(4_233_968_062) },
    Fxc { re: Fxr(2_483_838_842), im: Fxr(3_503_896_214) },
    Fxc { re: Fxr(18_446_744_070_205_655_402), im: Fxr(2_483_838_842) },
    Fxc { re: Fxr(3_635_650_898), im: Fxr(2_286_654_023) },
    Fxc { re: Fxr(18_446_744_071_422_897_593), im: Fxr(3_635_650_898) },
    Fxc { re: Fxr(953_884_839), im: Fxr(4_187_701_970) },
    Fxc { re: Fxr(18_446_744_069_521_849_646), im: Fxr(953_884_839) },
    Fxc { re: Fxr(4_011_896_955), im: Fxr(1_533_436_302) },
    Fxc { re: Fxr(18_446_744_072_176_115_314), im: Fxr(4_011_896_955) },
    Fxc { re: Fxr(1_752_536_335), im: Fxr(3_921_142_750) },
    Fxc { re: Fxr(18_446_744_069_788_408_866), im: Fxr(1_752_536_335) },
    Fxc { re: Fxr(3_119_688_816), im: Fxr(2_951_996_911) },
    Fxc { re: Fxr(18_446_744_070_757_554_705), im: Fxr(3_119_688_816) },
    Fxc { re: Fxr(118_576_083), im: Fxr(4_293_330_151) },
    Fxc { re: Fxr(18_446_744_069_416_221_465), im: Fxr(118_576_083) },
    Fxc { re: Fxr(4_290_420_185), im: Fxr(197_582_163) },
    Fxc { re: Fxr(18_446_744_073_511_969_453), im: Fxr(4_290_420_185) },
    Fxc { re: Fxr(2_894_073_520), im: Fxr(3_173_496_894) },
    Fxc { re: Fxr(18_446_744_070_536_054_722), im: Fxr(2_894_073_520) },
    Fxc { re: Fxr(3_888_219_974), im: Fxr(1_824_414_839) },
    Fxc { re: Fxr(18_446_744_071_885_136_777), im: Fxr(3_888_219_974) },
    Fxc { re: Fxr(1_459_330_606), im: Fxr(4_039_442_815) },
    Fxc { re: Fxr(18_446_744_069_670_108_801), im: Fxr(1_459_330_606) },
    Fxc { re: Fxr(4_169_434_596), im: Fxr(1_030_805_132) },
    Fxc { re: Fxr(18_446_744_072_678_746_484), im: Fxr(4_169_434_596) },
    Fxc { re: Fxr(2_219_346_178), im: Fxr(3_677_124_776) },
    Fxc { re: Fxr(18_446_744_070_032_426_840), im: Fxr(2_219_346_178) },
    Fxc { re: Fxr(3_457_583_240), im: Fxr(2_547_913_306) },
    Fxc { re: Fxr(18_446_744_071_161_638_310), im: Fxr(3_457_583_240) },
    Fxc { re: Fxr(643_233_779), im: Fxr(4_246_527_332) },
    Fxc { re: Fxr(18_446_744_069_463_024_284), im: Fxr(643_233_779) },
    Fxc { re: Fxr(4_250_394_200), im: Fxr(617_165_468) },
    Fxc { re: Fxr(18_446_744_073_092_386_148), im: Fxr(4_250_394_200) },
    Fxc { re: Fxr(2_569_080_674), im: Fxr(3_441_884_449) },
    Fxc { re: Fxr(18_446_744_070_267_667_167), im: Fxr(2_569_080_674) },
    Fxc { re: Fxr(3_690_673_207), im: Fxr(2_196_741_986) },
    Fxc { re: Fxr(18_446_744_071_512_809_630), im: Fxr(3_690_673_207) },
    Fxc { re: Fxr(1_056_368_897), im: Fxr(4_163_031_206) },
    Fxc { re: Fxr(18_446_744_069_546_520_410), im: Fxr(1_056_368_897) },
    Fxc { re: Fxr(4_048_321_058), im: Fxr(1_434_517_580) },
    Fxc { re: Fxr(18_446_744_072_275_034_036), im: Fxr(4_048_321_058) },
    Fxc { re: Fxr(1_848_238_164), im: Fxr(3_876_952_381) },
    Fxc { re: Fxr(18_446_744_069_832_599_235), im: Fxr(1_848_238_164) },
    Fxc { re: Fxr(3_191_194_855), im: Fxr(2_874_546_829) },
    Fxc { re: Fxr(18_446_744_070_835_004_787), im: Fxr(3_191_194_855) },
    Fxc { re: Fxr(223_903_967), im: Fxr(4_289_127_078) },
    Fxc { re: Fxr(18_446_744_069_420_424_538), im: Fxr(223_903_967) },
    Fxc { re: Fxr(4_275_557_289), im: Fxr(407_865_107) },
    Fxc { re: Fxr(18_446_744_073_301_686_509), im: Fxr(4_275_557_289) },
    Fxc { re: Fxr(2_734_871_369), im: Fxr(3_311_679_735) },
    Fxc { re: Fxr(18_446_744_070_397_871_881), im: Fxr(2_734_871_369) },
    Fxc { re: Fxr(3_794_016_650), im: Fxr(2_013_003_163) },
    Fxc { re: Fxr(18_446_744_071_696_548_453), im: Fxr(3_794_016_650) },
    Fxc { re: Fxr(1_259_366_714), im: Fxr(4_106_183_088) },
    Fxc { re: Fxr(18_446_744_069_603_368_528), im: Fxr(1_259_366_714) },
    Fxc { re: Fxr(4_113_833_119), im: Fxr(1_234_147_941) },
    Fxc { re: Fxr(18_446_744_072_475_403_675), im: Fxr(4_113_833_119) },
    Fxc { re: Fxr(2_036_244_917), im: Fxr(3_781_593_674) },
    Fxc { re: Fxr(18_446_744_069_927_957_942), im: Fxr(2_036_244_917) },
    Fxc { re: Fxr(3_328_398_249), im: Fxr(2_714_499_801) },
    Fxc { re: Fxr(18_446_744_070_995_051_815), im: Fxr(3_328_398_249) },
    Fxc { re: Fxr(434_091_755), im: Fxr(4_272_974_189) },
    Fxc { re: Fxr(18_446_744_069_436_577_427), im: Fxr(434_091_755) },
    Fxc { re: Fxr(4_214_991_540), im: Fxr(824_979_024) },
    Fxc { re: Fxr(18_446_744_072_884_572_592), im: Fxr(4_214_991_540) },
    Fxc { re: Fxr(2_397_100_839), im: Fxr(3_563_797_363) },
    Fxc { re: Fxr(18_446_744_070_145_754_253), im: Fxr(2_397_100_839) },
    Fxc { re: Fxr(3_578_438_609), im: Fxr(2_375_188_665) },
    Fxc { re: Fxr(18_446_744_071_334_362_951), im: Fxr(3_578_438_609) },
    Fxc { re: Fxr(850_826_195), im: Fxr(4_209_850_218) },
    Fxc { re: Fxr(18_446_744_069_499_701_398), im: Fxr(850_826_195) },
    Fxc { re: Fxr(3_973_056_236), im: Fxr(1_631_431_340) },
    Fxc { re: Fxr(18_446_744_072_078_120_276), im: Fxr(3_973_056_236) },
    Fxc { re: Fxr(1_655_778_843), im: Fxr(3_962_971_170) },
    Fxc { re: Fxr(18_446_744_069_746_580_446), im: Fxr(1_655_778_843) },
    Fxc { re: Fxr(3_046_303_593), im: Fxr(3_027_668_821) },
    Fxc { re: Fxr(18_446_744_070_681_882_795), im: Fxr(3_046_303_593) },
    Fxc { re: Fxr(13_176_774), im: Fxr(4_294_947_083) },
    Fxc { re: Fxr(18_446_744_069_414_604_533), im: Fxr(13_176_774) },
];
