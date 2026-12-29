//! Constant-time pure-integer IEEE-754 binary64 arithmetic (`Fpr`) matching `fn-dsa-sign 0.3.0`.
//!
//! Zero FPU instructions and zero `libm` calls; bit-identical across `x86_64`, `AArch64`, and
//! Cortex-M33 (`softfp` / `hard`).

use core::fmt;

use zeroize::Zeroize;

use crate::cast;

/// 63-bit magnitude mask (clears the sign bit).
const MAGNITUDE_MASK: u64 = 0x7FFF_FFFF_FFFF_FFFF;

/// 52-bit encoded mantissa mask.
const MANTISSA_MASK: u64 = 0x000F_FFFF_FFFF_FFFF;

/// 11-bit encoded exponent mask positioned at bits `52..63`.
const EXPONENT_FIELD_MASK: u64 = 0x7FF0_0000_0000_0000;

/// Sign bit positioned at bit 63.
const SIGN_BIT: u64 = 1_u64 << 63;

/// Implicit leading 1 bit of a 53-bit mantissa (`2^52`).
const IMPLICIT_ONE: u64 = 1_u64 << 52;

/// 11-bit exponent mask after shifting right by 52.
const EXPONENT_MASK: u32 = 0x7FF;

/// Exponent bias `1023` plus 53-bit mantissa alignment `53` equals `1076`.
const PACK_EXPONENT_BIAS: i32 = 1_076;

/// Exponent bias `1023` plus 55-bit addend alignment `55` equals `1078`.
const ADD_EXPONENT_BIAS: i32 = 1_078;

/// Exponent shift offset for `rint`, `floor`, and `trunc`: `1023 + 62 = 1085`.
const INT_CONV_BIAS: i32 = 1_085;

/// Bias subtracted in `mul`: `2 * (1023 + 52) - 50 = 2100`.
const MUL_EXPONENT_BIAS: i32 = 2_100;

/// IEEE-754 binary64 exponent bias `1023`.
const IEEE_BIAS: i32 = 1_023;

/// Rounding-table magic `0xC8`: bits 3, 6, 7 set for 3-bit patterns `011`, `110`, `111`.
const ROUND_EVEN_TABLE: u64 = 0xC8;

/// 25-bit limb mask for constant-time 53x53-bit multiplication via 32-bit products.
#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64", target_arch = "arm64ec")))]
const LIMB_25_MASK: u32 = 0x01FF_FFFF;

/// 9-bit mask for sticky-bit reduction from 64 bits to 55 bits.
const STICKY_9_MASK: u64 = 0x1FF;

/// 62-bit mask used in `rint` rounding sticky-bit fold.
const STICKY_62_MASK: u64 = 0x3FFF_FFFF_FFFF_FFFF;

/// 5-bit shift mask for 32-bit barrel-shifter decomposition.
#[cfg(not(target_pointer_width = "64"))]
const SHIFT_31_MASK: u32 = 0x1F;

/// 6-bit shift mask for 64-bit shift counts.
const SHIFT_63_MASK: u32 = 0x3F;

/// Restoring division bit iterations for 55-bit sticky mantissa.
#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64", target_arch = "arm64ec")))]
const DIV_STEPS: u32 = 55;

/// Restoring square-root bit iterations for 54-bit mantissa.
const SQRT_STEPS: u32 = 54;

/// Degree-3 Chebyshev reciprocal constant `c0 * 2^31` for `1 / (1 + x)` on `[0, 1)`.
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64", target_arch = "arm64ec"))]
const RECIP_C0: u64 = 2_143_761_839;

/// Degree-3 Chebyshev reciprocal constant `-c1 * 2^31` for `1 / (1 + x)` on `[0, 1)`.
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64", target_arch = "arm64ec"))]
const RECIP_C1: u64 = 2_024_663_959;

/// Degree-3 Chebyshev reciprocal constant `c2 * 2^31` for `1 / (1 + x)` on `[0, 1)`.
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64", target_arch = "arm64ec"))]
const RECIP_C2: u64 = 1_429_174_560;

/// Degree-3 Chebyshev reciprocal constant `-c3 * 2^31` for `1 / (1 + x)` on `[0, 1)`.
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64", target_arch = "arm64ec"))]
const RECIP_C3: u64 = 476_391_520;

/// 31-bit fractional mask used by Newton-Raphson initial reciprocal approximation.
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64", target_arch = "arm64ec"))]
const FRAC_31_MASK: u64 = 0x7FFF_FFFF;

/// Degree-12 polynomial coefficients for `expm_p63` (`2^63 * exp(-x)` on `[0, ln 2)`).
static EXPM_COEFFS: [u64; 13] = [
    0x0000_0004_7411_83A3,
    0x0000_0036_548C_FC06,
    0x0000_024F_DCBF_140A,
    0x0000_171D_939D_E045,
    0x0000_D00C_F58F_6F84,
    0x0006_8068_1CF7_96E3,
    0x002D_82D8_305B_0FEA,
    0x0111_1111_0E06_6FD0,
    0x0555_5555_5507_0F00,
    0x1555_5555_5581_FF00,
    0x4000_0000_0002_B400,
    0x7FFF_FFFF_FFFF_4800,
    0x8000_0000_0000_0000,
];

/// Pure-integer constant-time IEEE-754 binary64 value.
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub(crate) struct Fpr(u64);

const _: () = assert!(
    size_of::<Fpr>() == size_of::<u64>() && align_of::<Fpr>() == align_of::<u64>(),
    "Fpr has exact u64 layout"
);

impl Zeroize for Fpr {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn zeroize(&mut self) {
        self.0.zeroize();
    }
}

impl fmt::Debug for Fpr {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Fpr(<redacted>)")
    }
}

/// Constant-time dichotomic leading-zero step for a 32-bit word.
#[cfg(not(any(
    target_arch = "x86_64",
    target_arch = "aarch64",
    target_arch = "arm64ec",
    all(target_arch = "arm", target_abi = "eabihf"),
)))]
#[inline]
const fn lzcnt_step(word: u32, shift: u32, count: u32) -> (u32, u32) {
    let high = word.wrapping_shr(shift);
    let mask = (high.wrapping_sub(1).cast_signed().wrapping_shr(shift)).cast_unsigned();
    (high | (mask & word), count.wrapping_add(shift & mask))
}

/// Constant-time leading-zero count for a nonzero `u64` on hardware-CLZ targets.
#[cfg(any(
    target_arch = "x86_64",
    target_arch = "aarch64",
    target_arch = "arm64ec",
    all(target_arch = "arm", target_abi = "eabihf"),
))]
#[inline]
const fn lzcnt_nz(value: u64) -> u32 {
    value.leading_zeros()
}

/// Constant-time leading-zero count for a nonzero `u64` via dichotomic bit folding.
#[cfg(not(any(
    target_arch = "x86_64",
    target_arch = "aarch64",
    target_arch = "arm64ec",
    all(target_arch = "arm", target_abi = "eabihf"),
)))]
#[inline]
const fn lzcnt_nz(value: u64) -> u32 {
    let high = value >> 32;
    let mask = cast::truncate_u64_to_u32(high.wrapping_sub(1) >> 32);
    let word = cast::truncate_u64_to_u32(high) | (mask & cast::truncate_u64_to_u32(value));
    let count = mask & 32;
    let (word, count) = lzcnt_step(word, 16, count);
    let (word, count) = lzcnt_step(word, 8, count);
    let (word, count) = lzcnt_step(word, 4, count);
    let (word, count) = lzcnt_step(word, 2, count);
    count.wrapping_add(1_u32.wrapping_sub(word >> 1))
}

/// Constant-time unsigned right shift of `value` by `shift` (`0..=63`) on 64-bit targets.
#[cfg(target_pointer_width = "64")]
#[inline]
pub(crate) const fn ursh(value: u64, shift: u32) -> u64 {
    value.wrapping_shr(shift)
}

/// Constant-time unsigned right shift of `value` by `shift` (`0..=63`) on 32-bit targets.
#[cfg(not(target_pointer_width = "64"))]
#[inline]
pub(crate) const fn ursh(value: u64, shift: u32) -> u64 {
    let high_mask = u64_from_u32(shift >> 5_u32).wrapping_neg();
    let half = value ^ ((value ^ (value >> 32_u32)) & high_mask);
    half.wrapping_shr(shift & SHIFT_31_MASK)
}

/// Constant-time unsigned left shift of `value` by `shift` (`0..=63`) on 64-bit targets.
#[cfg(target_pointer_width = "64")]
#[inline]
const fn ulsh(value: u64, shift: u32) -> u64 {
    value.wrapping_shl(shift)
}

/// Constant-time unsigned left shift of `value` by `shift` (`0..=63`) on 32-bit targets.
#[cfg(not(target_pointer_width = "64"))]
#[inline]
const fn ulsh(value: u64, shift: u32) -> u64 {
    let high_mask = u64_from_u32(shift >> 5_u32).wrapping_neg();
    let half = value ^ ((value ^ (value << 32_u32)) & high_mask);
    half.wrapping_shl(shift & SHIFT_31_MASK)
}

/// Constant-time arithmetic right shift of `value` by `shift` (`0..=63`) on 64-bit targets.
#[cfg(target_pointer_width = "64")]
#[inline]
const fn irsh(value: i64, shift: u32) -> i64 {
    value.wrapping_shr(shift)
}

/// Constant-time arithmetic right shift of `value` by `shift` (`0..=63`) on 32-bit targets.
#[cfg(not(target_pointer_width = "64"))]
#[inline]
const fn irsh(value: i64, shift: u32) -> i64 {
    let high_mask = u64_from_u32(shift >> 5_u32).cast_signed().wrapping_neg();
    let half = value ^ ((value ^ (value >> 32_u32)) & high_mask);
    half.wrapping_shr(shift & SHIFT_31_MASK)
}

/// Normalizes `(mantissa, exponent)` so `2^63 <= mantissa < 2^64` (or `(0, exponent - 63)`).
#[inline]
const fn norm64(mantissa: u64, exponent: i32) -> (u64, i32) {
    let lead = lzcnt_nz(mantissa | 1);
    (ulsh(mantissa, lead), exponent.wrapping_sub(lead.cast_signed()))
}

/// Widens a `u32` to `u64` inside `const fn` without `as` casts.
#[inline]
const fn u64_from_u32(value: u32) -> u64 {
    let [b0, b1, b2, b3] = value.to_le_bytes();
    u64::from_le_bytes([b0, b1, b2, b3, 0, 0, 0, 0])
}

/// Computes the upper 64 bits of the 64x64->128 unsigned product `left * right` using native
/// 64-bit widening multiplication.
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64", target_arch = "arm64ec"))]
#[inline]
fn mul_high_u64(left: u64, right: u64) -> u64 {
    let prod = u128::from(left).wrapping_mul(u128::from(right));
    cast::truncate_u128_to_u64(prod >> 64_u32)
}

/// Computes the upper 64 bits of the 64x64->128 unsigned product `left * right` using only 32-bit
/// multiplications for cross-ISA constant-time execution.
#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64", target_arch = "arm64ec")))]
#[inline]
fn mul_high_u64(left: u64, right: u64) -> u64 {
    let left_low = u64::from(cast::truncate_u64_to_u32(left));
    let left_high = u64::from(cast::truncate_u64_to_u32(left >> 32));
    let right_low = u64::from(cast::truncate_u64_to_u32(right));
    let right_high = u64::from(cast::truncate_u64_to_u32(right >> 32));
    let low_prod = left_low.wrapping_mul(right_low);
    let mid_a = left_low.wrapping_mul(right_high).wrapping_add(low_prod >> 32);
    let mid_b = left_high.wrapping_mul(right_low);
    let mid_carry = u64::from(cast::truncate_u64_to_u32(mid_a))
        .wrapping_add(u64::from(cast::truncate_u64_to_u32(mid_b)))
        >> 32_u32;
    (mid_a >> 32)
        .wrapping_add(mid_b >> 32)
        .wrapping_add(mid_carry)
        .wrapping_add(left_high.wrapping_mul(right_high))
}

/// Computes the 55-or-56-bit sticky mantissa product `(left_m * right_m) >> 50 | sticky` on 64-bit
/// targets via native `u128` multiplication.
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64", target_arch = "arm64ec"))]
#[inline]
fn mul_mantissa_sticky(left_m: u64, right_m: u64) -> u64 {
    let prod = u128::from(left_m).wrapping_mul(u128::from(right_m));
    let upper = cast::truncate_u128_to_u64(prod >> 50_u32);
    let low = cast::truncate_u128_to_u64(prod) << 14_u32;
    upper | ((low | low.wrapping_neg()) >> 63_u32)
}

/// Computes the 55-or-56-bit sticky mantissa product using 32-bit products on 32-bit targets.
#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64", target_arch = "arm64ec")))]
#[inline]
fn mul_mantissa_sticky(left_m: u64, right_m: u64) -> u64 {
    let x0 = u64::from(cast::truncate_u64_to_u32(left_m) & LIMB_25_MASK);
    let x1 = u64::from(cast::truncate_u64_to_u32(left_m >> 25));
    let y0 = u64::from(cast::truncate_u64_to_u32(right_m) & LIMB_25_MASK);
    let y1 = u64::from(cast::truncate_u64_to_u32(right_m >> 25));

    let prod00 = x0.wrapping_mul(y0);
    let z0 = cast::truncate_u64_to_u32(prod00) & LIMB_25_MASK;
    let z1_init = cast::truncate_u64_to_u32(prod00 >> 25);

    let prod10 = x1.wrapping_mul(y0);
    let z1_mid = z1_init.wrapping_add(cast::truncate_u64_to_u32(prod10) & LIMB_25_MASK);
    let high_mid = cast::truncate_u64_to_u32(prod10 >> 25);

    let prod01 = x0.wrapping_mul(y1);
    let z1_full = z1_mid.wrapping_add(cast::truncate_u64_to_u32(prod01) & LIMB_25_MASK);
    let high_full = high_mid.wrapping_add(cast::truncate_u64_to_u32(prod01 >> 25));

    let prod11 = x1.wrapping_mul(y1);
    let upper = prod11.wrapping_add(u64::from(high_full.wrapping_add(z1_full >> 25)));
    let z1 = z1_full & LIMB_25_MASK;
    upper | u64::from((z0 | z1).wrapping_add(LIMB_25_MASK) >> 25_u32)
}

/// Computes the 55-or-56-bit sticky mantissa square using 3 multiplies (`x0*x1` computed once).
#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64", target_arch = "arm64ec")))]
#[inline]
fn sqr_mantissa_sticky(mantissa: u64) -> u64 {
    let x0 = u64::from(cast::truncate_u64_to_u32(mantissa) & LIMB_25_MASK);
    let x1 = u64::from(cast::truncate_u64_to_u32(mantissa >> 25));

    let prod00 = x0.wrapping_mul(x0);
    let z0 = cast::truncate_u64_to_u32(prod00) & LIMB_25_MASK;
    let z1_init = cast::truncate_u64_to_u32(prod00 >> 25);

    let twice_prod01 = x0.wrapping_mul(x1) << 1_u32;
    let z1_full = z1_init.wrapping_add(cast::truncate_u64_to_u32(twice_prod01) & LIMB_25_MASK);
    let high_full = cast::truncate_u64_to_u32(twice_prod01 >> 25);

    let prod11 = x1.wrapping_mul(x1);
    let upper = prod11.wrapping_add(u64::from(high_full.wrapping_add(z1_full >> 25)));
    let z1 = z1_full & LIMB_25_MASK;
    upper | u64::from((z0 | z1).wrapping_add(LIMB_25_MASK) >> 25_u32)
}

/// Computes exact `(floor((left_m << 54) / denom) << 1) | sticky` in constant time using a
/// zero-table degree-3 reciprocal polynomial, 3 integer Newton-Raphson steps, and exact `u128`
/// remainder verification.
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64", target_arch = "arm64ec"))]
fn div_quot(left_m: u64, denom: u64) -> u64 {
    let frac = (denom >> 21_u32) & FRAC_31_MASK;
    let poly2 = RECIP_C2.wrapping_sub(RECIP_C3.wrapping_mul(frac) >> 31_u32);
    let poly1 = RECIP_C1.wrapping_sub(poly2.wrapping_mul(frac) >> 31_u32);
    let est0 = RECIP_C0.wrapping_sub(poly1.wrapping_mul(frac) >> 31_u32);

    let d31 = denom >> 21_u32;
    let dr1 = d31.wrapping_mul(est0) >> 31_u32;
    let est1 = est0.wrapping_mul((1_u64 << 32_u32).wrapping_sub(dr1)) >> 31_u32;

    let denom63 = u128::from(denom << 11_u32);
    let dr2 = cast::truncate_u128_to_u64(denom63.wrapping_mul(u128::from(est1)) >> 31_u32);
    let est2 = cast::truncate_u128_to_u64(
        u128::from(est1).wrapping_mul(u128::from(dr2.wrapping_neg())) >> 31_u32,
    );

    let dr3 = cast::truncate_u128_to_u64(denom63.wrapping_mul(u128::from(est2)) >> 63_u32);
    let est3 = cast::truncate_u128_to_u64(
        u128::from(est2).wrapping_mul(u128::from(dr3.wrapping_neg())) >> 63_u32,
    );

    let q_est = cast::truncate_u128_to_u64(
        u128::from(left_m).wrapping_mul(u128::from(est3.wrapping_sub(2))) >> 61_u32,
    );
    let numer = u128::from(left_m) << 54_u32;
    let rem = cast::truncate_u128_to_u64(
        numer.wrapping_sub(u128::from(q_est).wrapping_mul(u128::from(denom))),
    );
    let ge_mask = (rem.wrapping_sub(denom) >> 63_u32).wrapping_sub(1);
    let q_exact = q_est.wrapping_add(ge_mask & 1);
    let r_exact = rem.wrapping_sub(denom & ge_mask);
    let sticky = (r_exact | r_exact.wrapping_neg()) >> 63_u32;
    (q_exact << 1_u32) | sticky
}

/// Computes exact `(floor((left_m << 54) / denom) << 1) | sticky` via constant-time restoring
/// bit-by-bit division.
#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64", target_arch = "arm64ec")))]
fn div_quot(mut rem: u64, denom: u64) -> u64 {
    let mut quot: u64 = 0;
    let mut bit: u32 = 0;
    // Bound: fixed 55-iteration restoring division loop.
    while bit < DIV_STEPS {
        let borrow = (rem.wrapping_sub(denom) >> 63_u32).wrapping_sub(1);
        rem = rem.wrapping_sub(borrow & denom);
        quot |= borrow & 1;
        rem <<= 1_u32;
        quot <<= 1_u32;
        bit = bit.wrapping_add(1);
    }
    quot | ((rem | rem.wrapping_neg()) >> 63_u32)
}

impl Fpr {
    /// Positive zero (`+0.0`).
    pub(crate) const ZERO: Self = Self::from_bits(0);

    /// Positive one (`+1.0`).
    pub(crate) const ONE: Self = Self::from_i64(1);

    /// Constructs an `Fpr` directly from its IEEE-754 binary64 bit pattern.
    #[inline]
    pub(crate) const fn from_bits(bits: u64) -> Self {
        Self(bits)
    }

    /// Converts `integer * 2^scale` to `Fpr` (`integer != i64::MIN`).
    #[inline]
    pub(crate) const fn scaled(integer: i64, scale: i32) -> Self {
        let sign = (integer >> 63).cast_unsigned();
        let magnitude = (integer.cast_unsigned() ^ sign).wrapping_sub(sign);
        let (norm_m, norm_e) = norm64(magnitude, scale.wrapping_add(9));
        let sticky = (norm_m | (norm_m & STICKY_9_MASK).wrapping_add(STICKY_9_MASK)) >> 9_u32;
        Self::make_z(sign, norm_e, sticky)
    }

    /// Converts a signed 64-bit integer (`!= i64::MIN`) to `Fpr`.
    #[inline]
    pub(crate) const fn from_i64(integer: i64) -> Self {
        Self::scaled(integer, 0)
    }

    /// Converts a signed 32-bit integer to `Fpr` (exact).
    #[inline]
    pub(crate) fn from_i32(integer: i32) -> Self {
        Self::scaled(i64::from(integer), 0)
    }

    /// Divides every element of `values` by `2^shift` (`1 <= shift <= 9`).
    pub(crate) fn slice_div2e(values: &mut [Self], shift: u32) {
        let delta = u64::from(shift) << 52_u32;
        for slot in values.iter_mut() {
            let bits = slot.0;
            let decremented = bits.wrapping_sub(delta);
            let underflow = ((bits ^ decremented).cast_signed() >> 11).cast_unsigned();
            *slot = Self(decremented.wrapping_add(underflow & delta));
        }
    }

    /// Returns `-self`.
    #[inline]
    pub(crate) const fn neg(self) -> Self {
        Self(self.0 ^ SIGN_BIT)
    }

    /// Returns `self / 2`.
    #[inline]
    pub(crate) const fn half(self) -> Self {
        let bits = self.0;
        let decremented = bits.wrapping_sub(IMPLICIT_ONE);
        Self(decremented.wrapping_add(((bits ^ decremented) >> 11) & IMPLICIT_ONE))
    }

    /// Returns `self * 2^63`.
    #[inline]
    pub(crate) const fn mul2p63(self) -> Self {
        let bits = self.0;
        let nonzero = (bits & EXPONENT_FIELD_MASK).wrapping_add(EXPONENT_FIELD_MASK).cast_signed();
        let delta = (nonzero >> 11).cast_unsigned() & (63_u64 << 52_u32);
        Self(bits.wrapping_add(delta))
    }

    /// Rounds `self` to the nearest integer (ties to even); `|self| <= 2^63 - 1`.
    #[inline]
    pub(crate) fn rint(self) -> i64 {
        let mantissa = ((self.0 << 10_u32) | (1_u64 << 62_u32)) & MAGNITUDE_MASK;
        let exponent = cast::truncate_u64_to_u32(self.0 >> 52) & EXPONENT_MASK;
        let shift = INT_CONV_BIAS.wrapping_sub(exponent.cast_signed());
        let in_range_mask = (i64::from(shift.wrapping_sub(64)) >> 14).cast_unsigned();
        let masked_m = mantissa & in_range_mask;
        let shift_u32 = shift.cast_unsigned() & SHIFT_63_MASK;
        let dropped = ulsh(masked_m, 63_u32.wrapping_sub(shift_u32));
        let sticky = (dropped & STICKY_62_MASK).wrapping_add(STICKY_62_MASK) >> 1_u32;
        let low3 = (dropped | sticky) >> 61_u32;
        let carry = ROUND_EVEN_TABLE.wrapping_shr(cast::truncate_u64_to_u32(low3)) & 1;
        let rounded = ursh(masked_m, shift_u32).wrapping_add(carry);
        let sign = (self.0.cast_signed() >> 63).cast_unsigned();
        (rounded ^ sign).wrapping_sub(sign).cast_signed()
    }

    /// Rounds `self` toward negative infinity; `|self| <= 2^63 - 1`.
    #[inline]
    pub(crate) const fn floor(self) -> i64 {
        let mantissa = ((self.0 << 10_u32) | (1_u64 << 62_u32)) & MAGNITUDE_MASK;
        let sign = self.0.cast_signed() >> 63_u32;
        let signed_m = (mantissa.cast_signed() ^ sign).wrapping_sub(sign);
        let exponent = cast::truncate_u64_to_u32(self.0 >> 52) & EXPONENT_MASK;
        let shift = INT_CONV_BIAS.wrapping_sub(exponent.cast_signed());
        let clamped = (shift | (63_i32.wrapping_sub(shift) >> 16)).cast_unsigned() & SHIFT_63_MASK;
        irsh(signed_m, clamped)
    }

    /// Rounds `self` toward zero; `|self| <= 2^63 - 1`.
    #[inline]
    pub(crate) const fn trunc(self) -> i64 {
        let mantissa = ((self.0 << 10_u32) | (1_u64 << 62_u32)) & MAGNITUDE_MASK;
        let exponent = cast::truncate_u64_to_u32(self.0 >> 52) & EXPONENT_MASK;
        let shift = INT_CONV_BIAS.wrapping_sub(exponent.cast_signed());
        let clamped = (shift | (63_i32.wrapping_sub(shift) >> 16)).cast_unsigned() & SHIFT_63_MASK;
        let truncated = ursh(mantissa, clamped).cast_signed();
        let sign = self.0.cast_signed() >> 63_u32;
        (truncated ^ sign).wrapping_sub(sign)
    }

    /// Adds `self` and `other` with strict IEEE-754 round-ties-to-even.
    #[inline]
    pub(crate) fn add(self, other: Self) -> Self {
        let raw_x = self.0;
        let raw_y = other.0;
        let diff_mag = (raw_x & MAGNITUDE_MASK).wrapping_sub(raw_y & MAGNITUDE_MASK);
        let swap_check = diff_mag | (diff_mag.wrapping_sub(1) & raw_x);
        let swap_mask = (raw_x ^ raw_y) & (swap_check.cast_signed() >> 63).cast_unsigned();
        let first = raw_x ^ swap_mask;
        let second = raw_y ^ swap_mask;

        let first_top = cast::truncate_u64_to_u32(first >> 52);
        let first_sign = first_top >> 11_u32;
        let first_exp_u = first_top & EXPONENT_MASK;
        let first_m = ((first & MANTISSA_MASK) << 3_u32)
            | (u64::from((first_exp_u.wrapping_add(EXPONENT_MASK)) >> 11_u32) << 55_u32);
        let first_exp = first_exp_u.cast_signed().wrapping_sub(ADD_EXPONENT_BIAS);

        let second_top = cast::truncate_u64_to_u32(second >> 52);
        let second_sign = second_top >> 11_u32;
        let second_exp_u = second_top & EXPONENT_MASK;
        let second_m = ((second & MANTISSA_MASK) << 3_u32)
            | (u64::from((second_exp_u.wrapping_add(EXPONENT_MASK)) >> 11_u32) << 55_u32);
        let second_exp = second_exp_u.cast_signed().wrapping_sub(ADD_EXPONENT_BIAS);

        let exp_diff = first_exp.wrapping_sub(second_exp);
        let shift_keep = i64::from(exp_diff.wrapping_sub(60) >> 16_u32).cast_unsigned();
        let aligned_m = second_m & shift_keep;
        let shift = exp_diff.cast_unsigned() & SHIFT_63_MASK;
        let low_mask = ulsh(1, shift).wrapping_sub(1);
        let shifted_m = ursh(aligned_m | (aligned_m & low_mask).wrapping_add(low_mask), shift);

        let sub_mask = u64::from(first_sign ^ second_sign).wrapping_neg();
        let sum_m = first_m.wrapping_add(shifted_m.wrapping_sub((shifted_m << 1) & sub_mask));
        let (norm_m, norm_e) = norm64(sum_m, first_exp);
        let sticky = (norm_m | (norm_m & STICKY_9_MASK).wrapping_add(STICKY_9_MASK)) >> 9_u32;
        Self::make_z(u64::from(first_sign), norm_e.wrapping_add(9), sticky)
    }

    /// Subtracts `other` from `self`.
    #[inline]
    pub(crate) fn sub(self, other: Self) -> Self {
        self.add(other.neg())
    }

    /// Multiplies `self` by `other` with strict IEEE-754 round-ties-to-even.
    #[inline]
    pub(crate) fn mul(self, other: Self) -> Self {
        let left_m = (self.0 & MANTISSA_MASK) | IMPLICIT_ONE;
        let right_m = (other.0 & MANTISSA_MASK) | IMPLICIT_ONE;
        let sticky = mul_mantissa_sticky(left_m, right_m);
        let extra_shift = cast::truncate_u64_to_u32(sticky >> 55) & 1;
        let norm_m = sticky.wrapping_shr(extra_shift) | (sticky & 1);

        let left_exp = (cast::truncate_u64_to_u32(self.0 >> 52) & EXPONENT_MASK).cast_signed();
        let right_exp = (cast::truncate_u64_to_u32(other.0 >> 52) & EXPONENT_MASK).cast_signed();
        let prod_exp = left_exp
            .wrapping_add(right_exp)
            .wrapping_sub(MUL_EXPONENT_BIAS)
            .wrapping_add(extra_shift.cast_signed());
        let sign = (self.0 ^ other.0) >> 63_u32;

        let zero_mask = (left_exp.wrapping_sub(1) | right_exp.wrapping_sub(1)) >> 16_u32;
        let final_exp = prod_exp ^ (zero_mask & (prod_exp ^ (-PACK_EXPONENT_BIAS)));
        let final_m = norm_m & !i64::from(zero_mask).cast_unsigned();
        Self::make(sign, final_exp, final_m)
    }

    /// Squares `self`.
    #[cfg(any(target_arch = "x86_64", target_arch = "aarch64", target_arch = "arm64ec"))]
    #[inline]
    pub(crate) fn square(self) -> Self {
        self.mul(self)
    }

    /// Squares `self` using 32-bit specialized squaring (`x0 * x1` computed once).
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64", target_arch = "arm64ec")))]
    #[inline]
    pub(crate) fn square(self) -> Self {
        let mantissa = (self.0 & MANTISSA_MASK) | IMPLICIT_ONE;
        let sticky = sqr_mantissa_sticky(mantissa);
        let extra_shift = cast::truncate_u64_to_u32(sticky >> 55_u32) & 1;
        let norm_m = sticky.wrapping_shr(extra_shift) | (sticky & 1);

        let exp = (cast::truncate_u64_to_u32(self.0 >> 52_u32) & EXPONENT_MASK).cast_signed();
        let prod_exp = exp
            .wrapping_shl(1)
            .wrapping_sub(MUL_EXPONENT_BIAS)
            .wrapping_add(extra_shift.cast_signed());
        let zero_mask = exp.wrapping_sub(1) >> 16_u32;
        let final_exp = prod_exp ^ (zero_mask & (prod_exp ^ (-PACK_EXPONENT_BIAS)));
        let final_m = norm_m & !i64::from(zero_mask).cast_unsigned();
        Self::make(0, final_exp, final_m)
    }

    /// Divides `self` by nonzero `other` in constant time with strict round-ties-to-even.
    pub(crate) fn div(self, other: Self) -> Self {
        let left_m = (self.0 & MANTISSA_MASK) | IMPLICIT_ONE;
        let denom = (other.0 & MANTISSA_MASK) | IMPLICIT_ONE;
        let quot = div_quot(left_m, denom);
        self.finish_div(other, quot)
    }

    /// Computes the square root of a non-negative `self` using constant-time bit-by-bit extraction.
    pub(crate) fn sqrt(self) -> Self {
        let mut rem = (self.0 & MANTISSA_MASK) | IMPLICIT_ONE;
        let raw_exp = cast::truncate_u64_to_u32(self.0 >> 52) & EXPONENT_MASK;
        let mut exp = raw_exp.cast_signed().wrapping_sub(IEEE_BIAS);

        let odd_mask = i64::from((exp & 1).wrapping_neg()).cast_unsigned();
        rem = rem.wrapping_add(odd_mask & rem);
        exp >>= 1_u32;
        rem <<= 1_u32;

        let mut quot: u64 = 0;
        let mut sum: u64 = 0;
        let mut bit_val = 1_u64 << 53_u32;
        let mut step: u32 = 0;
        // Bound: fixed 54-iteration restoring square-root loop.
        while step < SQRT_STEPS {
            let trial = sum.wrapping_add(bit_val);
            let ge_mask = (rem.wrapping_sub(trial) >> 63).wrapping_sub(1);
            sum = sum.wrapping_add((bit_val << 1) & ge_mask);
            rem = rem.wrapping_sub(trial & ge_mask);
            quot = quot.wrapping_add(bit_val & ge_mask);
            rem <<= 1_u32;
            bit_val >>= 1_u32;
            step = step.wrapping_add(1);
        }
        quot <<= 1_u32;
        quot |= (rem | rem.wrapping_neg()) >> 63_u32;
        exp = exp.wrapping_sub(54);
        let nonzero_mask = u64::from(raw_exp.wrapping_add(EXPONENT_MASK) >> 11_u32).wrapping_neg();
        Self::make_z(0, exp, quot & nonzero_mask)
    }

    /// Computes `floor(2^63 * scale * exp(-self))` for `0 <= self < ln(2)` and `0 <= scale < 1`.
    pub(crate) fn expm_p63(self, scale: Self) -> u64 {
        let [mut poly, rest @ ..] = EXPM_COEFFS;
        let fixed_x = self.mul2p63().trunc().cast_unsigned() << 1_u32;
        for coeff in rest {
            poly = coeff.wrapping_sub(mul_high_u64(fixed_x, poly));
        }
        let fixed_scale = scale.mul2p63().trunc().cast_unsigned() << 1_u32;
        mul_high_u64(fixed_scale, poly)
    }

    /// Normalizes and packs the 56-bit sticky quotient `quot` for `self / other`.
    #[inline]
    fn finish_div(self, other: Self, quot: u64) -> Self {
        let extra_shift = cast::truncate_u64_to_u32(quot >> 55) & 1;
        let norm_q = quot.wrapping_shr(extra_shift) | (quot & 1);

        let left_exp = (cast::truncate_u64_to_u32(self.0 >> 52) & EXPONENT_MASK).cast_signed();
        let right_exp = (cast::truncate_u64_to_u32(other.0 >> 52) & EXPONENT_MASK).cast_signed();
        let quot_exp = left_exp
            .wrapping_sub(right_exp)
            .wrapping_sub(55)
            .wrapping_add(extra_shift.cast_signed());
        let sign = (self.0 ^ other.0) >> 63_u32;

        let zero_mask = left_exp.wrapping_sub(1) >> 16_u32;
        let final_exp = quot_exp ^ (zero_mask & (quot_exp ^ (-PACK_EXPONENT_BIAS)));
        let keep_mask = !i64::from(zero_mask).cast_unsigned();
        Self::make(sign & keep_mask, final_exp, norm_q & keep_mask)
    }

    /// Packs `(sign, exponent, mantissa)` with round-ties-to-even from a 55-bit sticky mantissa.
    #[inline]
    const fn make(sign: u64, exponent: i32, mantissa: u64) -> Self {
        let carry = ROUND_EVEN_TABLE.wrapping_shr(cast::truncate_u64_to_u32(mantissa) & 7) & 1;
        let biased = u64_from_u32(exponent.wrapping_add(PACK_EXPONENT_BIAS).cast_unsigned());
        Self(
            (sign << 63).wrapping_add(biased << 52).wrapping_add(mantissa >> 2).wrapping_add(carry),
        )
    }

    /// Packs `(sign, exponent, mantissa)` like [`Self::make`], zeroing the exponent when
    /// `mantissa == 0`.
    #[inline]
    const fn make_z(sign: u64, exponent: i32, mantissa: u64) -> Self {
        let nonzero_mask = cast::truncate_u64_to_u32(mantissa >> 54).wrapping_neg();
        let biased = exponent.wrapping_add(PACK_EXPONENT_BIAS).cast_unsigned() & nonzero_mask;
        let carry = ROUND_EVEN_TABLE.wrapping_shr(cast::truncate_u64_to_u32(mantissa) & 7) & 1;
        Self(
            (sign << 63)
                .wrapping_add(u64_from_u32(biased) << 52)
                .wrapping_add(mantissa >> 2)
                .wrapping_add(carry),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::falcon::fft;
    use crate::hash::sha2;

    /// Reference restoring division matching `fn-dsa-sign 0.3.0`.
    fn div_restoring_ref(left: Fpr, right: Fpr) -> Fpr {
        let mut rem = (left.0 & MANTISSA_MASK) | IMPLICIT_ONE;
        let denom = (right.0 & MANTISSA_MASK) | IMPLICIT_ONE;
        let mut quot: u64 = 0;
        for _ in 0_u32..55 {
            let borrow = (rem.wrapping_sub(denom) >> 63_u32).wrapping_sub(1);
            rem = rem.wrapping_sub(borrow & denom);
            quot |= borrow & 1;
            rem <<= 1_u32;
            quot <<= 1_u32;
        }
        quot |= (rem | rem.wrapping_neg()) >> 63_u32;
        left.finish_div(right, quot)
    }

    /// 25-bit limb mask for the 32-bit squaring reference oracle.
    const MASK_25: u32 = 0x01FF_FFFF;

    /// Reference 32-bit specialized squaring (`x0 * x1` computed once).
    fn square_32_ref(value: Fpr) -> Fpr {
        let mantissa = (value.0 & MANTISSA_MASK) | IMPLICIT_ONE;
        let x0 = u64::from(cast::truncate_u64_to_u32(mantissa) & MASK_25);
        let x1 = u64::from(cast::truncate_u64_to_u32(mantissa >> 25_u32));
        let prod00 = x0.wrapping_mul(x0);
        let z0 = cast::truncate_u64_to_u32(prod00) & MASK_25;
        let z1_init = cast::truncate_u64_to_u32(prod00 >> 25_u32);
        let twice_prod01 = x0.wrapping_mul(x1) << 1_u32;
        let z1_full = z1_init.wrapping_add(cast::truncate_u64_to_u32(twice_prod01) & MASK_25);
        let high_full = cast::truncate_u64_to_u32(twice_prod01 >> 25_u32);
        let prod11 = x1.wrapping_mul(x1);
        let upper = prod11.wrapping_add(u64::from(high_full.wrapping_add(z1_full >> 25_u32)));
        let z1 = z1_full & MASK_25;
        let sticky = upper | u64::from((z0 | z1).wrapping_add(MASK_25) >> 25_u32);
        let extra_shift = cast::truncate_u64_to_u32(sticky >> 55_u32) & 1;
        let norm_m = sticky.wrapping_shr(extra_shift) | (sticky & 1);
        let exp = (cast::truncate_u64_to_u32(value.0 >> 52_u32) & EXPONENT_MASK).cast_signed();
        let prod_exp = exp
            .wrapping_shl(1)
            .wrapping_sub(MUL_EXPONENT_BIAS)
            .wrapping_add(extra_shift.cast_signed());
        let zero_mask = exp.wrapping_sub(1) >> 16_u32;
        let final_exp = prod_exp ^ (zero_mask & (prod_exp ^ (-PACK_EXPONENT_BIAS)));
        let final_m = norm_m & !i64::from(zero_mask).cast_unsigned();
        Fpr::make(0, final_exp, final_m)
    }

    #[test]
    fn fpr_newton_raphson_div_and_square32_match_restoring_bit_for_bit() {
        let neg_zero = Fpr::ZERO.neg();
        assert_eq!(neg_zero.floor(), -1);
        assert_eq!(neg_zero.div(Fpr::ONE).0, Fpr::ZERO.0);
        assert_eq!(div_restoring_ref(neg_zero, Fpr::ONE).0, Fpr::ZERO.0);

        let edge_mantissas: [u64; 10] = [
            0,
            1,
            2,
            3,
            (1_u64 << 51_u32) - 1,
            1_u64 << 51_u32,
            (1_u64 << 51_u32) + 1,
            (1_u64 << 52_u32) - 3,
            (1_u64 << 52_u32) - 2,
            (1_u64 << 52_u32) - 1,
        ];
        let edge_exps: [u64; 4] = [1_003, 1_022, 1_023, 1_043];
        for &sign_a in &[0_u64, SIGN_BIT] {
            for &exp_a in &edge_exps {
                for &m_a in &edge_mantissas {
                    let left = Fpr::from_bits(sign_a | (exp_a << 52_u32) | m_a);
                    assert_eq!(left.square().0, square_32_ref(left).0);
                    for &sign_b in &[0_u64, SIGN_BIT] {
                        for &m_b in &edge_mantissas {
                            let right = Fpr::from_bits(sign_b | (1_023_u64 << 52_u32) | m_b);
                            assert_eq!(left.div(right).0, div_restoring_ref(left, right).0);
                        }
                    }
                }
            }
        }
        assert_eq!(Fpr::ZERO.square().0, square_32_ref(Fpr::ZERO).0);
        assert_eq!(neg_zero.square().0, square_32_ref(neg_zero).0);

        let mut state: u64 = 0x517C_C1B7_2722_0A95;
        let mut next_u64 = || {
            state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut mixed = state;
            mixed = (mixed ^ (mixed >> 30_u32)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            mixed = (mixed ^ (mixed >> 27_u32)).wrapping_mul(0x94D0_49BB_1331_11EB);
            mixed ^ (mixed >> 31_u32)
        };
        for _ in 0_usize..20_000 {
            let raw_a = next_u64();
            let raw_b = next_u64();
            let exp_a = 900_u64 + ((raw_a >> 52_u32) % 256);
            let exp_b = 900_u64 + ((raw_b >> 52_u32) % 256);
            let sign_a = raw_a & SIGN_BIT;
            let sign_b = raw_b & SIGN_BIT;
            let left = Fpr::from_bits(sign_a | (exp_a << 52_u32) | (raw_a & MANTISSA_MASK));
            let right = Fpr::from_bits(sign_b | (exp_b << 52_u32) | (raw_b & MANTISSA_MASK));
            assert_eq!(left.div(right).0, div_restoring_ref(left, right).0);
            assert_eq!(left.square().0, square_32_ref(left).0);
            let near = Fpr::from_bits(sign_a | (exp_a << 52_u32) | ((raw_b & MANTISSA_MASK) ^ 1));
            assert_eq!(near.div(right).0, div_restoring_ref(near, right).0);
        }
    }

    #[test]
    fn compacted_fft_root_table_matches_exact_roots() {
        let mut hasher = sha2::Sha256::EMPTY;
        for level in 1_u32..=9 {
            let blocks = 1_usize << level;
            let half_blocks = blocks >> 1_u32;
            for block in 0..half_blocks {
                let (re_f, im_f) = fft::gm_fft_root(blocks, block);
                hasher.update(&re_f.0.to_le_bytes());
                hasher.update(&im_f.0.to_le_bytes());
                let norm_sq = re_f.square().add(im_f.square());
                let ulp_diff = norm_sq.0.abs_diff(Fpr::ONE.0);
                assert!(ulp_diff <= 2, "blocks={blocks} block={block} ulp_diff={ulp_diff}");
                if (block & 1) == 1 {
                    let (even_re, even_im) = fft::gm_fft_root(blocks, block - 1);
                    assert_eq!(re_f, even_im.neg());
                    assert_eq!(im_f, even_re);
                }
            }
        }
        let (pi4_re, pi4_im) = fft::gm_fft_root(2, 0);
        assert_eq!(pi4_re, pi4_im);

        let mut digest = [0_u8; sha2::SHA256_DIGEST_BYTES];
        hasher.finalize(&mut digest);
        let expected: [u8; sha2::SHA256_DIGEST_BYTES] = [
            0x3B, 0xFD, 0xA7, 0x03, 0x4B, 0x09, 0xA3, 0x4E, 0xCE, 0x6E, 0x5F, 0x0D, 0xA7, 0x6C,
            0xE8, 0xB3, 0x4A, 0xBE, 0xBD, 0x7B, 0x0C, 0xC4, 0x6E, 0x9F, 0x92, 0x30, 0xD1, 0xC6,
            0x97, 0x01, 0x48, 0xA7,
        ];
        assert_eq!(digest, expected);
    }
}
