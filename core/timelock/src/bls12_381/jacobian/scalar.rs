//! The scratch of the secret scalar multiplications: its table of subset sums, the base-x digits
//! of a scalar and the digits of a window.

use zeroize::{Zeroize, Zeroizing};

use crate::bls12_381::field::{self, InverseError, montgomery};
use crate::bls12_381::jacobian::{
    self, CombEntry, Coordinate, HomogeneousMut, HomogeneousRef, Jacobian, ScalarScratch,
};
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

/// Bit positions in `infinity_mask` for the four basis slots (`1, 2, 4, 8`).
const BASIS_BITS: [u32; jacobian::BASIS_LEN] = [1, 2, 4, 8];

/// Bit positions in `infinity_mask` for the eleven sum slots (`3, 5, 6, 7, 9..=15`).
const SUM_BITS: [u32; jacobian::SUM_SLOTS] = [3, 5, 6, 7, 9, 10, 11, 12, 13, 14, 15];

impl<F: Coordinate> ScalarScratch<F> {
    /// Scratch of zeros.
    pub const ZERO: Self = Self {
        table: [CombEntry { x: F::ZERO, y: F::ZERO }; jacobian::NONZERO_TABLE_LEN],
        points: [Jacobian { x: F::ZERO, y: F::ZERO, z: F::ZERO }; jacobian::SCRATCH_POINTS],
        selected: CombEntry { x: F::ZERO, y: F::ZERO },
        extra_z: [F::ZERO; jacobian::EXTRA_Z_SLOTS],
        values: [F::ZERO; jacobian::INTERNAL_VALUES],
        conditions: [0; jacobian::CONDITIONS],
        infinity_mask: 0,
        digits: [0; jacobian::BASIS_LEN],
        quotient: [0; field::FR_LIMBS],
        field: F::SCRATCH_ZERO,
    };

    /// Returns mutable references to the four affine basis slots (`table[0, 1, 3, 7]`) and the
    /// infinity bitmask so callers can build an affine basis directly in scratch.
    pub(crate) const fn basis_slots_mut(
        &mut self,
    ) -> ([&mut CombEntry<F>; jacobian::BASIS_LEN], &mut u64) {
        let [t1, t2, _, t4, _, _, _, t8, ..] = &mut self.table;
        ([t1, t2, t4, t8], &mut self.infinity_mask)
    }

    /// Batch-normalizes four Jacobian basis points `(X, Y, Z)` into affine `(x, y)` in
    /// `table[0, 1, 3, 7]` (or `(0, 1)` with its bit set in `infinity_mask` when `Z == 0`) in
    /// constant time with one field inversion.
    pub(crate) fn load_and_normalize_basis(
        &mut self,
        basis: &[Jacobian<F>; jacobian::BASIS_LEN],
    ) -> Result<(), InverseError> {
        let Self {
            table,
            points: _,
            selected: _,
            extra_z: _,
            values,
            conditions: _,
            infinity_mask,
            digits: _,
            quotient: _,
            field,
        } = self;
        *infinity_mask = 1;
        let [p0, p1, p2, p3, z0, z1, z2, z3, inv, z_inv, z_inv2] = values;
        let mut prefixes = [p0, p1, p2, p3];
        let mut safe_zs = [z0, z1, z2, z3];
        let one = F::ONE;
        let zero = F::ZERO;
        let infinity_entry = CombEntry { x: zero, y: one };
        *z_inv = one;
        // reason: `basis`, `prefixes`, `safe_zs`, and `BASIS_BITS` all hold `BASIS_LEN = 4` items.
        for (((point, prefix), safe_z), bit) in
            basis.iter().zip(prefixes.iter_mut()).zip(safe_zs.iter_mut()).zip(BASIS_BITS)
        {
            **prefix = *z_inv;
            let is_zero = point.z.zero_flag_in_timing();
            // reason: `bit` is in `BASIS_BITS = [1, 2, 4, 8]`, below `u64::BITS`.
            *infinity_mask |= is_zero.wrapping_shl(bit);
            **safe_z = point.z;
            safe_z.select_assign_in_timing(is_zero, &one);
            F::mul_into_in_timing(prefix, safe_z, z_inv);
        }
        F::inverse_direct_into_in_timing(z_inv, field, inv)?;
        let [t1, t2, _, t4, _, _, _, t8, ..] = table;
        let slots = [t1, t2, t4, t8];
        // reason: `basis`, `slots`, and `safe_zs` all hold `BASIS_LEN = 4` items.
        let basis_slots =
            basis.iter().rev().zip(slots.into_iter().rev()).zip(safe_zs.into_iter().rev());
        // reason: `basis_slots`, `prefixes`, and `BASIS_BITS` all hold `BASIS_LEN = 4` items.
        for ((((point, slot), safe_z), prefix), bit) in
            basis_slots.zip(prefixes.into_iter().rev()).zip(BASIS_BITS.into_iter().rev())
        {
            F::mul_into_in_timing(prefix, inv, z_inv);
            F::mul_into_in_timing(inv, safe_z, prefix);
            *inv = *prefix;
            F::square_into_in_timing(z_inv, z_inv2);
            F::mul_into_in_timing(&point.x, z_inv2, &mut slot.x);
            F::mul_into_in_timing(z_inv2, z_inv, prefix);
            F::mul_into_in_timing(&point.y, prefix, &mut slot.y);
            // reason: `bit` is in `BASIS_BITS = [1, 2, 4, 8]`, below `u64::BITS`.
            let is_zero = infinity_mask.wrapping_shr(bit) & 1;
            slot.select_assign_in_timing(is_zero, &infinity_entry);
        }
        Ok(())
    }

    /// Fills the eleven sum entries of `table` from the four affine basis points in
    /// `table[0, 1, 3, 7]` and writes their temporary homogeneous `Z` coordinates into `points`,
    /// `selected`, and `extra_z`.
    pub(crate) fn fill_table_from_basis(&mut self) {
        let Self {
            table,
            points,
            selected,
            extra_z,
            values,
            conditions: _,
            infinity_mask,
            digits: _,
            quotient: _,
            field: _,
        } = self;
        let Some((work, [z1, z2, z4, ..])) =
            values.split_first_chunk_mut::<{ jacobian::MIXED_ADD_VALUES }>()
        else {
            return;
        };
        let mask = *infinity_mask;
        let zero = F::ZERO;
        let one = F::ONE;
        *z1 = F::select_in_timing((mask >> 1_u32) & 1, &zero, &one);
        *z2 = F::select_in_timing((mask >> 2_u32) & 1, &zero, &one);
        *z4 = F::select_in_timing((mask >> 4_u32) & 1, &zero, &one);
        let inf2 = (mask >> 2_u32) & 1;
        let inf4 = (mask >> 4_u32) & 1;
        let inf8 = (mask >> 8_u32) & 1;

        let [t1, t2, t3, t4, t5, t6, t7, t8, t9, t10, t11, t12, t13, t14, t15] = table;
        let [p0, p1] = points;
        let CombEntry { x: sx, y: sy } = selected;
        let [ez0, ez1, ez2] = extra_z;
        let [z3, z5, z6, z7, z9, z10, z11, z12, z13, z14, z15] = [
            &mut p0.x, &mut p0.y, &mut p0.z, &mut p1.x, &mut p1.y, &mut p1.z, sx, sy, ez0, ez1, ez2,
        ];

        add_sum_entry(t1, z1, t2, inf2, work, t3, z3);
        add_sum_entry(t1, z1, t4, inf4, work, t5, z5);
        add_sum_entry(t2, z2, t4, inf4, work, t6, z6);
        add_sum_entry(t3, z3, t4, inf4, work, t7, z7);
        add_sum_entry(t1, z1, t8, inf8, work, t9, z9);
        add_sum_entry(t2, z2, t8, inf8, work, t10, z10);
        add_sum_entry(t3, z3, t8, inf8, work, t11, z11);
        add_sum_entry(t4, z4, t8, inf8, work, t12, z12);
        add_sum_entry(t5, z5, t8, inf8, work, t13, z13);
        add_sum_entry(t6, z6, t8, inf8, work, t14, z14);
        add_sum_entry(t7, z7, t8, inf8, work, t15, z15);
    }

    /// Scales all eleven homogeneous sum entries (`3, 5, 6, 7, 9..=15`) to affine `(x, y)` in
    /// constant time with one field inversion, marking any `Z == 0` entry in `infinity_mask`.
    pub(crate) fn normalize_table(&mut self) -> Result<(), InverseError> {
        let Self {
            table,
            points,
            selected,
            extra_z,
            values,
            conditions: _,
            infinity_mask,
            digits: _,
            quotient: _,
            field,
        } = self;
        let [p0, p1] = points;
        let CombEntry { x: sx, y: sy } = selected;
        let [ez0, ez1, ez2] = extra_z;
        let mut sum_zs = [
            &mut p0.x, &mut p0.y, &mut p0.z, &mut p1.x, &mut p1.y, &mut p1.z, sx, sy, ez0, ez1, ez2,
        ];
        let zero = F::ZERO;
        let one = F::ONE;
        let infinity_entry = CombEntry { x: zero, y: one };
        let mut product = Zeroizing::new(one);
        // reason: `values`, `sum_zs`, and `SUM_BITS` all hold `SUM_SLOTS = 11` items.
        for ((prefix, z_slot), bit) in values.iter_mut().zip(sum_zs.iter_mut()).zip(SUM_BITS) {
            *prefix = *product;
            let is_zero = z_slot.zero_flag_in_timing();
            // reason: `bit` is in `SUM_BITS` (`3..=15`), below `u64::BITS`.
            *infinity_mask |= is_zero.wrapping_shl(bit);
            z_slot.select_assign_in_timing(is_zero, &one);
            F::mul_into_in_timing(prefix, z_slot, &mut product);
        }
        let mut inverse = Zeroizing::new(zero);
        F::inverse_direct_into_in_timing(&product, field, &mut inverse)?;
        let z_inverse = &mut product;
        let [_, _, t3, _, t5, t6, t7, _, t9, t10, t11, t12, t13, t14, t15] = table;
        let sum_entries = [t3, t5, t6, t7, t9, t10, t11, t12, t13, t14, t15];
        // reason: `sum_entries`, `sum_zs`, `values`, and `SUM_BITS` all hold `SUM_SLOTS = 11` items.
        for (((entry, z_safe), prefix), bit) in sum_entries
            .into_iter()
            .rev()
            .zip(sum_zs.into_iter().rev())
            .zip(values.iter_mut().rev())
            .zip(SUM_BITS.into_iter().rev())
        {
            F::mul_into_in_timing(prefix, &inverse, z_inverse);
            F::mul_into_in_timing(&inverse, z_safe, prefix);
            *inverse = *prefix;
            F::mul_into_in_timing(&entry.x, z_inverse, z_safe);
            entry.x = *z_safe;
            F::mul_into_in_timing(&entry.y, z_inverse, z_safe);
            entry.y = *z_safe;
            // reason: `bit` is in `SUM_BITS` (`3..=15`), below `u64::BITS`.
            let is_zero = infinity_mask.wrapping_shr(bit) & 1;
            entry.select_assign_in_timing(is_zero, &infinity_entry);
        }
        Ok(())
    }
}

impl<F: Coordinate> Zeroize for ScalarScratch<F> {
    // laws: unverified -- wipes generic scalar scratch state through foreign zeroize crate
    fn zeroize(&mut self) {
        for entry in &mut self.table {
            entry.x.zeroize();
            entry.y.zeroize();
        }
        for point in &mut self.points {
            point.zeroize();
        }
        self.selected.x.zeroize();
        self.selected.y.zeroize();
        for value in self.extra_z.iter_mut().chain(&mut self.values) {
            value.zeroize();
        }
        wipe::words(&mut self.conditions);
        self.infinity_mask.zeroize();
        wipe::words(&mut self.digits);
        wipe::words(&mut self.quotient);
        self.field.zeroize();
    }
}

/// Adds one affine basis point to a homogeneous table entry into a sum entry and its temporary `Z`.
fn add_sum_entry<F: Coordinate>(
    point_entry: &CombEntry<F>,
    point_z: &F,
    addend: &CombEntry<F>,
    addend_infinity: u64,
    work: &mut [F; jacobian::MIXED_ADD_VALUES],
    output_entry: &mut CombEntry<F>,
    output_z: &mut F,
) {
    Jacobian::add_mixed_homogeneous_secret(
        &HomogeneousRef::from_parts(point_entry, point_z),
        addend,
        addend_infinity,
        work,
        &mut HomogeneousMut::from_parts(output_entry, output_z),
    );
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
        let take = bittensor_timing::opaque_u64(u64::from(!borrow));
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
/// 2-by-1 division by x three times (since any canonical scalar `< r < x^4`, the final single
/// remaining limb is already `< x`).
// reason: acts as a barrier so the division is compiled once for an unknown operand.
#[inline(never)]
pub(crate) fn decompose<F: Coordinate>(
    scalar: &[u8; field::FR_BYTES],
    scratch: &mut ScalarScratch<F>,
) {
    let ScalarScratch {
        table: _,
        points: _,
        selected: _,
        extra_z: _,
        values: _,
        conditions: _,
        infinity_mask: _,
        digits,
        quotient,
        field: _,
    } = scratch;
    let (words, _) = scalar.as_chunks::<{ size_of::<u64>() }>();
    // reason: both hold four words.
    for (limb, word) in quotient.iter_mut().zip(words) {
        *limb = bittensor_timing::opaque_u64(u64::from_le_bytes(*word));
    }
    let [low_digits @ .., top_digit] = digits;
    let mut limbs_left = quotient.len();
    for digit in low_digits {
        let mut remainder: u64 = 0;
        for limb in quotient.iter_mut().take(limbs_left).rev() {
            let (next_limb, next_remainder) = div_2by1_curve_parameter(remainder, *limb);
            *limb = next_limb;
            remainder = next_remainder;
        }
        *digit = remainder;
        limbs_left = limbs_left.saturating_sub(1);
    }
    let [last_quotient, ..] = *quotient;
    *top_digit = last_quotient;
}

/// Returns the four bits of window `bit` of the base-x digits, digit `i` giving bit `i`.
// reason: acts as a barrier so each digit is read as an unknown operand.
#[inline(never)]
pub(crate) fn endomorphism_digit(digits: &[u64; jacobian::BASIS_LEN], bit: u32) -> u64 {
    let mut output: u64 = 0;
    for digit in digits.iter().rev() {
        output = (output << 1_u32) | (bittensor_timing::opaque_u64(*digit).wrapping_shr(bit) & 1);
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
        let column = bittensor_timing::opaque_u64(u64::from_le_bytes(*word));
        output = (output << 1_u32) | (column.wrapping_shr(bit) & 1);
    }
    output
}

/// Returns 1 when `value` equals the public `expected` and 0 otherwise, by branchless arithmetic.
// reason: acts as a barrier so the comparison is compiled for an unknown operand.
#[inline(never)]
pub(crate) fn equal_small(value: u64, expected: u64) -> u64 {
    let diff = bittensor_timing::opaque_u64(value) ^ expected;
    // reason: bit 63 of `x | -x` is 1 iff `x != 0`, without a branch.
    ((diff | diff.wrapping_neg()) >> 63_u32) ^ 1
}

/// Returns 1 when `value` is nonzero and 0 otherwise, by branchless arithmetic.
// reason: acts as a barrier so the comparison is compiled for an unknown operand.
#[inline(never)]
pub(crate) fn nonzero_small(value: u64) -> u64 {
    let observed = bittensor_timing::opaque_u64(value);
    // reason: bit 63 of `x | -x` is 1 iff `x != 0`, without a branch.
    (observed | observed.wrapping_neg()) >> 63_u32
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

    #[test]
    fn equal_and_nonzero_small_match_exact_predicates() {
        let samples = [0_u64, 1, 2, 7, 15, 16, 1 << 63_u32, u64::MAX];
        for &left in &samples {
            assert_eq!(nonzero_small(left), u64::from(left != 0));
            for &right in &samples {
                assert_eq!(equal_small(left, right), u64::from(left == right));
            }
        }
    }
}
