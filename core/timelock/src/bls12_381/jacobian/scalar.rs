//! The scratch of the secret scalar multiplications: its table of subset sums, the base-x digits
//! of a scalar and the digits of a window.

use zeroize::Zeroize;

use crate::bls12_381::field::{self, InverseError, montgomery};
use crate::bls12_381::jacobian::{self, Coordinate, Jacobian, ScalarScratch};
use crate::wipe;

/// Normalized 64-bit reciprocal `floor((2^128 - 1) / CURVE_PARAMETER) - 2^64` for Granlund-
/// Montgomery 2-by-1 division by `CURVE_PARAMETER`.
const CURVE_PARAMETER_RECIPROCAL: u64 = {
    let [b0, b1, b2, b3, b4, b5, b6, b7] = field::CURVE_PARAMETER.to_le_bytes();
    let divisor = u128::from_le_bytes([b0, b1, b2, b3, b4, b5, b6, b7, 0, 0, 0, 0, 0, 0, 0, 0]);
    let quotient = u128::MAX / divisor;
    assert!(quotient >> u64::BITS == 1, "CURVE_PARAMETER must have its high bit set");
    montgomery::low_word(quotient)
};

impl<F: Coordinate> ScalarScratch<F> {
    /// Scratch of zeros.
    pub const ZERO: Self = Self {
        table: [Jacobian { x: F::ZERO, y: F::ZERO, z: F::ZERO }; jacobian::TABLE_LEN],
        points: [Jacobian { x: F::ZERO, y: F::ZERO, z: F::ZERO }; jacobian::SCRATCH_POINTS],
        values: [F::ZERO; jacobian::SCALAR_VALUES],
        conditions: [0; jacobian::CONDITIONS],
        digits: [0; jacobian::BASIS_LEN],
        quotient: [0; field::FR_LIMBS],
        field: F::SCRATCH_ZERO,
    };

    /// Returns mutable references to the four basis slots `table[1]`, `table[2]`, `table[4]`,
    /// `table[8]` so callers can build the basis directly in scratch without stack copies.
    pub(crate) const fn basis_slots_mut(&mut self) -> [&mut Jacobian<F>; jacobian::BASIS_LEN] {
        let [_, t1, t2, _, t4, _, _, _, t8, ..] = &mut self.table;
        [t1, t2, t4, t8]
    }

    /// Copies the four basis points into `table[1]`, `table[2]`, `table[4]`, `table[8]`.
    pub(crate) const fn load_basis(&mut self, basis: &[Jacobian<F>; jacobian::BASIS_LEN]) {
        let [b0, b1, b2, b3] = basis;
        let [t1, t2, t4, t8] = self.basis_slots_mut();
        *t1 = *b0;
        *t2 = *b1;
        *t4 = *b2;
        *t8 = *b3;
    }

    /// Fills the remaining twelve entries of `table` from the four basis points already written
    /// in `table[1]`, `table[2]`, `table[4]`, and `table[8]`, in homogeneous projective
    /// coordinates.
    pub(crate) fn fill_table_from_basis(&mut self) {
        let Self { table, points: _, values, conditions, digits: _, quotient: _, field: _ } = self;
        let [t0, t1, t2, t3, t4, t5, t6, t7, t8, t9, t10, t11, t12, t13, t14, t15] = table;
        *t0 = Jacobian::INFINITY;
        Jacobian::add_mixed_homogeneous_secret(t1, t2, values, conditions, t3);
        Jacobian::add_mixed_homogeneous_secret(t1, t4, values, conditions, t5);
        Jacobian::add_mixed_homogeneous_secret(t2, t4, values, conditions, t6);
        Jacobian::add_mixed_homogeneous_secret(t3, t4, values, conditions, t7);
        Jacobian::add_mixed_homogeneous_secret(t1, t8, values, conditions, t9);
        Jacobian::add_mixed_homogeneous_secret(t2, t8, values, conditions, t10);
        Jacobian::add_mixed_homogeneous_secret(t3, t8, values, conditions, t11);
        Jacobian::add_mixed_homogeneous_secret(t4, t8, values, conditions, t12);
        Jacobian::add_mixed_homogeneous_secret(t5, t8, values, conditions, t13);
        Jacobian::add_mixed_homogeneous_secret(t6, t8, values, conditions, t14);
        Jacobian::add_mixed_homogeneous_secret(t7, t8, values, conditions, t15);
    }

    /// Scales every finite homogeneous entry of the table to `Z = 1` with one inversion.
    pub(crate) fn normalize_table(&mut self) -> Result<(), InverseError> {
        let mut product = F::ONE;
        // reason: `values` and `table` both hold `TABLE_LEN = 16` elements.
        for (prefix, point) in self.values.iter_mut().zip(&self.table) {
            *prefix = product;
            if !point.z.is_zero() && !point.z.eql(&F::ONE) {
                product = product.mul_in_timing(&point.z);
            }
        }
        let mut inverse = product.inverse()?;
        // reason: `values` and `table` both hold `TABLE_LEN = 16` elements.
        for (point, prefix) in self.table.iter_mut().zip(&self.values).rev() {
            if point.z.is_zero() || point.z.eql(&F::ONE) {
                continue;
            }
            let point_z = point.z;
            let z_inverse = prefix.mul_in_timing(&inverse);
            inverse = inverse.mul_in_timing(&point_z);
            point.x = point.x.mul_in_timing(&z_inverse);
            point.y = point.y.mul_in_timing(&z_inverse);
            point.z = F::ONE;
        }
        Ok(())
    }
}

impl<F: Coordinate> Zeroize for ScalarScratch<F> {
    fn zeroize(&mut self) {
        for point in self.table.iter_mut().chain(&mut self.points) {
            point.zeroize();
        }
        for value in &mut self.values {
            value.zeroize();
        }
        wipe::words(&mut self.conditions);
        wipe::words(&mut self.digits);
        wipe::words(&mut self.quotient);
        self.field.zeroize();
    }
}

/// Constant-time 2-by-1 division `(high * 2^64 + low) / CURVE_PARAMETER`, returning `(quotient,
/// remainder)` with `0 <= remainder < CURVE_PARAMETER`, for any `high < CURVE_PARAMETER`.
fn div_2by1_curve_parameter(high: u64, low: u64) -> (u64, u64) {
    let divisor = u128::from(field::CURVE_PARAMETER);
    let dividend = (u128::from(high) << u64::BITS) | u128::from(low);
    // reason: high < CURVE_PARAMETER implies high * (RECIP + 2^64) + low < 2^128.
    let q_sum = u128::from(high)
        .wrapping_mul(u128::from(CURVE_PARAMETER_RECIPROCAL))
        .wrapping_add(dividend);
    let mut quotient_word = montgomery::high_word(q_sum);
    // reason: quotient_word <= true quotient, so quotient_word * divisor <= dividend.
    let mut remainder = dividend.wrapping_sub(u128::from(quotient_word).wrapping_mul(divisor));

    for _ in 0_u32..2_u32 {
        let (reduced, borrow) = remainder.overflowing_sub(divisor);
        let take = timing::opaque_u64(u64::from(!borrow));
        // reason: two's-complement negation produces all-ones when take == 1 and zero when 0.
        let half_mask = u128::from(0_u64.wrapping_sub(take));
        let mask = half_mask | (half_mask << u64::BITS);
        // reason: true quotient fits in u64 because high < CURVE_PARAMETER.
        quotient_word = quotient_word.wrapping_add(take);
        remainder = (reduced & mask) | (remainder & !mask);
    }

    (quotient_word, montgomery::low_word(remainder))
}

/// Writes the four base-x digits of the scalar into the scratch, by constant-time Barrett
/// 2-by-1 division by x, four times.
// reason: acts as a barrier so the division is compiled once for an unknown operand.
#[inline(never)]
pub(crate) fn decompose<F: Coordinate>(
    scalar: &[u8; field::FR_BYTES],
    scratch: &mut ScalarScratch<F>,
) {
    let ScalarScratch { table: _, points: _, values: _, conditions: _, digits, quotient, field: _ } =
        scratch;
    let (words, _) = scalar.as_chunks::<{ size_of::<u64>() }>();
    // reason: both hold four words.
    for (limb, word) in quotient.iter_mut().zip(words) {
        *limb = timing::opaque_u64(u64::from_le_bytes(*word));
    }
    let mut limbs_left = quotient.len();
    for digit in digits.iter_mut() {
        let mut remainder: u64 = 0;
        for limb in quotient.iter_mut().take(limbs_left).rev() {
            let (next_limb, next_remainder) = div_2by1_curve_parameter(remainder, *limb);
            *limb = next_limb;
            remainder = next_remainder;
        }
        *digit = remainder;
        limbs_left = limbs_left.saturating_sub(1);
    }
}

/// Returns the four bits of window `bit` of the base-x digits, digit `i` giving bit `i`.
// reason: acts as a barrier so each digit is read as an unknown operand.
#[inline(never)]
pub(crate) fn endomorphism_digit(digits: &[u64; jacobian::BASIS_LEN], bit: u32) -> u64 {
    let mut output: u64 = 0;
    for digit in digits.iter().rev() {
        output = (output << 1_u32) | (timing::opaque_u64(*digit).wrapping_shr(bit) & 1);
    }
    output
}

/// Returns the four bits of the scalar at `bit`, `bit + 64`, `bit + 128` and `bit + 192`, the
/// bit at `bit + 64 i` giving bit `i`.
// reason: acts as a barrier so each byte is read as an unknown operand.
#[inline(never)]
pub(crate) fn comb_digit(scalar: &[u8; field::FR_BYTES], bit: u32) -> u64 {
    let (words, _) = scalar.as_chunks::<{ size_of::<u64>() }>();
    let mut output: u64 = 0;
    for word in words.iter().rev() {
        let column = timing::opaque_u64(u64::from_le_bytes(*word));
        output = (output << 1_u32) | (column.wrapping_shr(bit) & 1);
    }
    output
}

/// Returns 1 when `value` equals the public `expected` and 0 otherwise.
// reason: acts as a barrier so the comparison is compiled for an unknown operand.
#[inline(never)]
pub(crate) fn equal_small(value: u64, expected: u64) -> u64 {
    u64::from(timing::opaque_u64(value) == expected)
}

/// Returns 1 when `value` is nonzero and 0 otherwise.
// reason: acts as a barrier so the comparison is compiled for an unknown operand.
#[inline(never)]
pub(crate) fn nonzero_small(value: u64) -> u64 {
    u64::from(timing::opaque_u64(value) != 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bls12_381::field::{Fp, Fr};

    #[test]
    fn barrett_2by1_division_matches_exact_u128_division_on_boundaries() {
        let divisor = u128::from(field::CURVE_PARAMETER);
        let highs = [
            0_u64,
            1,
            2,
            field::CURVE_PARAMETER / 2,
            field::CURVE_PARAMETER - 2,
            field::CURVE_PARAMETER - 1,
        ];
        let lows = [
            0_u64,
            1,
            field::CURVE_PARAMETER - 1,
            field::CURVE_PARAMETER,
            field::CURVE_PARAMETER + 1,
            u64::MAX - 1,
            u64::MAX,
        ];
        for &u1 in &highs {
            for &u0 in &lows {
                let dividend = (u128::from(u1) << 64_u32) | u128::from(u0);
                let (quotient_word, remainder) = div_2by1_curve_parameter(u1, u0);
                assert_eq!(u128::from(quotient_word), dividend / divisor, "u1={u1:#x} u0={u0:#x}");
                assert_eq!(u128::from(remainder), dividend % divisor, "u1={u1:#x} u0={u0:#x}");
            }
        }
    }

    #[test]
    fn decompose_reconstructs_boundary_scalars() {
        let mut scratch = ScalarScratch::<Fp>::ZERO;
        let scalars = [
            Fr::ZERO.encode(),
            Fr::ONE.encode(),
            Fr::ONE.neg().encode(),
            [
                0xFF, 0xFE, 0xFD, 0xFC, 0xFB, 0xFA, 0xF9, 0xF8, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66,
                0x77, 0x88, 0x99, 0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0x12, 0x34, 0x56, 0x78, 0x9A, 0xBC,
                0xDE, 0xF0, 0x01, 0x70,
            ],
        ];
        for bytes in &scalars {
            decompose(bytes, &mut scratch);
            for &digit in &scratch.digits {
                assert!(digit < field::CURVE_PARAMETER);
            }
            let mut acc = [0_u64; field::FR_LIMBS];
            for &digit in scratch.digits.iter().rev() {
                let mut carry = u128::from(digit);
                for limb in &mut acc {
                    let prod = u128::from(*limb) * u128::from(field::CURVE_PARAMETER) + carry;
                    *limb = montgomery::low_word(prod);
                    carry = u128::from(montgomery::high_word(prod));
                }
                assert_eq!(carry, 0);
            }
            let (words, _) = bytes.as_chunks::<8>();
            let expected = [
                u64::from_le_bytes(words[0]),
                u64::from_le_bytes(words[1]),
                u64::from_le_bytes(words[2]),
                u64::from_le_bytes(words[3]),
            ];
            assert_eq!(acc, expected);
        }
    }
}
