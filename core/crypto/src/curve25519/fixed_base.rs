//! Constant-time multiplication of the base point by a secret scalar.
//!
//! The scalar is written in 64 signed radix-16 digits. The odd digits are
//! added first, from a table row per pair of digits, the sum is multiplied
//! by 16, and the even digits follow. Every digit reads every entry of its
//! row.

use core::array;

use bittensor_timing::Choice;
use zeroize::Zeroizing;

use crate::curve25519::base_table;
use crate::curve25519::coordinates::{self, AffineNiels, Completed, PackedAffineNiels};
use crate::curve25519::edwards::Edwards25519;
use crate::curve25519::field::arithmetic;
use crate::curve25519::scalar::{self, CanonicalScalar};
use crate::wipe::SecretBytes;

/// Signed radix-16 digits of a byte.
const DIGITS_PER_BYTE: usize = 2;

/// Signed radix-16 digits of a scalar.
const DIGIT_COUNT: usize = DIGITS_PER_BYTE * scalar::ENCODED_BYTES;

/// Horner passes over the compact 16-row packed table.
const HORNER_PASSES: usize = 4;

/// Index of the most significant Horner pass (no prior doubling).
const LAST_HORNER_PASS: usize = HORNER_PASSES - 1;

/// Maximum magnitude of a signed radix-16 window digit.
const MAX_WINDOW_DIGIT: u8 = 8;

/// Bits of a digit.
const DIGIT_BITS: u32 = 4;

/// The bits of a nibble.
const NIBBLE_MASK: u8 = 0x0F;

/// Half the radix: the bound from which a digit carries.
const HALF_RADIX: i8 = 8;

/// The radix.
const RADIX: i8 = 16;

/// Doublings that multiply the sum of the odd digits by the radix.
const RADIX_DOUBLINGS: u32 = 4;

/// Position of the sign of a digit in its byte.
const SIGN_SHIFT: u32 = u8::BITS - 1;

/// Position of the borrow of a magnitude comparison in 16 bits.
const COMPARE_SHIFT: u32 = u8::BITS;

/// Position of bit 251 of a scalar in its top byte.
const BIT251_SHIFT: u32 = 3;

/// Position of bit 252 of a scalar in its top byte.
const BIT252_SHIFT: u32 = 4;

/// Returns `scalar` times the base point.
///
/// When bits 251 and 252 of `scalar` are both clear, the product is that of
/// L minus `scalar`, negated: the same point.
pub(crate) fn mul_base(scalar: &CanonicalScalar) -> Edwards25519 {
    // reason: the two identities are copied first, so that the copy routine runs before any byte
    // of the scalar is in a register. Copied after the digits, on Cortex-M33 it was called with
    // a nibble of a digit still in the callee-saved r5, which its register save can store.
    let mut output = Edwards25519::IDENTITY;
    let mut selected = Zeroizing::new(AffineNiels::IDENTITY);
    let mut completed = Zeroizing::new(Completed::ZERO);
    let mut representative = Zeroizing::new(SecretBytes::ZERO);
    scalar.select_negated(takes_negated(scalar), representative.expose_secret_mut());
    let mut digits = Zeroizing::new([0_i8; DIGIT_COUNT]);
    signed_radix16(representative.expose_secret(), &mut digits);
    if cfg!(target_pointer_width = "32") {
        accumulate_16_rows(
            &base_table::BASE_POINT_RADIX16_PACKED,
            &digits,
            &mut selected,
            &mut completed,
            &mut output,
        );
    } else {
        accumulate_32_rows(
            &base_table::BASE_POINT_RADIX16,
            &digits,
            &mut selected,
            &mut completed,
            &mut output,
        );
    }
    let negated_x = Zeroizing::new(arithmetic::neg(&output.x));
    let negated_t = Zeroizing::new(arithmetic::neg(&output.t));
    let use_negated = takes_negated(scalar);
    arithmetic::conditional_assign(&negated_x, use_negated, &mut output.x);
    arithmetic::conditional_assign(&negated_t, use_negated, &mut output.t);
    output
}

/// Accumulates all 64 signed radix-16 digits in two passes over the 32-row 64-bit table.
fn accumulate_32_rows(
    table: &[[AffineNiels; base_table::TABLE_COLUMNS]; base_table::TABLE_ROWS],
    digits: &[i8; DIGIT_COUNT],
    selected: &mut AffineNiels,
    completed: &mut Completed,
    output: &mut Edwards25519,
) {
    let (pairs, _) = digits.as_chunks::<DIGITS_PER_BYTE>();
    // reason: the table has one row per pair of digits: 32 rows and 32 pairs.
    for (row, [_, odd]) in table.iter().zip(pairs) {
        select_window(row, *odd, selected);
        coordinates::add_affine_niels(selected, output, completed);
    }
    coordinates::double_repeated(RADIX_DOUBLINGS, output);
    // reason: the table has one row per pair of digits: 32 rows and 32 pairs.
    for (row, [even, _]) in table.iter().zip(pairs) {
        select_window(row, *even, selected);
        coordinates::add_affine_niels(selected, output, completed);
    }
}

/// Accumulates all 64 signed radix-16 digits in four Horner passes over the 16-row packed table.
fn accumulate_16_rows(
    table: &[[PackedAffineNiels; base_table::TABLE_COLUMNS]; base_table::COMPACT_TABLE_ROWS],
    digits: &[i8; DIGIT_COUNT],
    selected: &mut AffineNiels,
    completed: &mut Completed,
    output: &mut Edwards25519,
) {
    let (quads, _) = digits.as_chunks::<HORNER_PASSES>();
    for pass in (0..HORNER_PASSES).rev() {
        if pass < LAST_HORNER_PASS {
            coordinates::double_repeated(RADIX_DOUBLINGS, output);
        }
        // reason: the 16-row table has one row per 4 digits (16 rows and 16 quads).
        for (row, quad) in table.iter().zip(quads) {
            let Some(&digit) = quad.get(pass) else {
                unreachable!("pass is in 0..4 and quad has length 4")
            };
            select_window_packed(row, digit, selected);
            coordinates::add_affine_niels(selected, output, completed);
        }
    }
}

/// Whether the product is taken on L - `scalar`: bits 251 and 252 of `scalar` are both clear.
///
/// Each use reads the top byte again, so that the byte, or the choice made from it, is not held
/// in a register across the calls of the multiplication, where a callee would save it to the
/// stack.
fn takes_negated(scalar: &CanonicalScalar) -> Choice {
    let [.., top] = scalar.expose_secret();
    let [byte] = bittensor_timing::read_opaque(array::from_ref(top));
    let high = ((byte >> BIT251_SHIFT) | (byte >> BIT252_SHIFT)) & 1;
    Choice::from_low_bit(high ^ 1)
}

/// Writes to `digits` the 64 signed radix-16 digits of `scalar`, each in [-8, 8)
/// except the top one, which takes the last carry.
fn signed_radix16(scalar: &[u8; scalar::ENCODED_BYTES], digits: &mut [i8; DIGIT_COUNT]) {
    let (pairs, _) = digits.as_chunks_mut::<DIGITS_PER_BYTE>();
    // reason: the 64 digits are 32 pairs, one per byte of the scalar.
    for ([low, high], byte) in pairs.iter_mut().zip(scalar) {
        *low = (byte & NIBBLE_MASK).cast_signed();
        *high = (byte >> DIGIT_BITS).cast_signed();
    }
    // reason: nibbles lie in [0, 15] and a carry is 0 or 1, so a sum is at most 16 and a
    // normalized digit lies in [-8, 7].
    let mut carry: i8 = 0;
    let [body @ .., top] = digits;
    for digit in body {
        *digit = digit.wrapping_add(carry);
        carry = digit.wrapping_add(HALF_RADIX) >> DIGIT_BITS;
        *digit = digit.wrapping_sub(carry.wrapping_mul(RADIX));
    }
    *top = top.wrapping_add(carry);
}

/// Writes `digit` times the base multiple of `row` into `selected`, where entry
/// j of the row holds j + 1 times it, reading every entry in one fused scan.
// reason: barrier keeping 1 out-of-line copy shared by both digit loops of `mul_base`, writing in
// place to avoid a 120-byte struct return copy and a 120-byte negated temporary.
#[inline(never)]
pub(crate) fn select_window(
    row: &[AffineNiels; base_table::TABLE_COLUMNS],
    digit: i8,
    selected: &mut AffineNiels,
) {
    let bits = digit.cast_unsigned();
    let negative = bits >> SIGN_SHIFT;
    let mask = 0_u8.wrapping_sub(negative);
    let magnitude = (bits ^ mask).wrapping_add(negative);
    selected.reset_identity();
    // reason: both the digit range 1..=8 and `row` have TABLE_COLUMNS = 8 entries.
    for (candidate_magnitude, candidate) in (1_u8..=MAX_WINDOW_DIGIT).zip(row) {
        let difference = u16::from(magnitude ^ candidate_magnitude);
        let matches = difference.wrapping_sub(1) >> COMPARE_SHIFT;
        let [matches_low, _] = matches.to_le_bytes();
        selected.conditional_assign(candidate, Choice::from_low_bit(matches_low));
    }
    selected.conditional_negate(Choice::from_low_bit(negative));
}

/// Scans an 8-entry packed row in constant time into `selected`, unpacking once after selection.
// reason: barrier keeping 1 out-of-line copy for the 96-byte packed table scan.
#[inline(never)]
pub(crate) fn select_window_packed(
    row: &[PackedAffineNiels; base_table::TABLE_COLUMNS],
    digit: i8,
    selected: &mut AffineNiels,
) {
    let bits = digit.cast_unsigned();
    let negative = bits >> SIGN_SHIFT;
    let mask = 0_u8.wrapping_sub(negative);
    let magnitude = (bits ^ mask).wrapping_add(negative);
    let mut picked = Zeroizing::new(PackedAffineNiels::IDENTITY);
    // reason: both the digit range 1..=8 and `row` have TABLE_COLUMNS = 8 entries.
    for (candidate_magnitude, candidate) in (1_u8..=MAX_WINDOW_DIGIT).zip(row) {
        let difference = u16::from(magnitude ^ candidate_magnitude);
        let matches = difference.wrapping_sub(1) >> COMPARE_SHIFT;
        let [matches_low, _] = matches.to_le_bytes();
        picked.conditional_assign(candidate, Choice::from_low_bit(matches_low));
    }
    picked.unpack_into(selected);
    selected.conditional_negate(Choice::from_low_bit(negative));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Returns the little-endian bytes of the sum of `digits[i]` times 16^i,
    /// or `None` when the sum is negative or needs more than 32 bytes.
    fn value_of(digits: &[i8; DIGIT_COUNT]) -> Option<[u8; 32]> {
        let mut bytes = [0_u8; 32];
        let mut carry = 0_i16;
        // reason: the 64 digits are 32 pairs, one per byte.
        for (byte, [low, high]) in bytes.iter_mut().zip(digits.as_chunks::<DIGITS_PER_BYTE>().0) {
            let sum = i16::from(*high)
                .checked_mul(16)?
                .checked_add(i16::from(*low))?
                .checked_add(carry)?;
            *byte = u8::try_from(sum.checked_rem_euclid(256)?).ok()?;
            carry = sum.checked_div_euclid(256)?;
        }
        if carry == 0 { Some(bytes) } else { None }
    }

    #[test]
    fn signed_digits_lie_in_range_and_sum_to_the_scalar() {
        let order_minus_one = [
            0xEC, 0xD3, 0xF5, 0x5C, 0x1A, 0x63, 0x12, 0x58, 0xD6, 0x9C, 0xF7, 0xA2, 0xDE, 0xF9,
            0xDE, 0x14, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x10,
        ];
        let mut small = [0_u8; 32];
        small[0] = 0x9F;
        for bytes in [[0_u8; 32], small, order_minus_one, [0x77; 32]] {
            let mut digits = [0_i8; DIGIT_COUNT];
            signed_radix16(&bytes, &mut digits);
            let [body @ .., _] = digits;
            assert!(body.iter().all(|digit| (-8..8).contains(digit)), "{digits:?}");
            assert_eq!(value_of(&digits), Some(bytes));
        }
        let mut digits = [0_i8; DIGIT_COUNT];
        signed_radix16(&small, &mut digits);
        assert_eq!(digits[..3], [-1, -6, 1]);
    }

    #[test]
    fn packed_16_row_multiplication_matches_32_row_multiplication() {
        let packed_table = &base_table::BASE_POINT_RADIX16_PACKED;
        let order_minus_one = [
            0xEC, 0xD3, 0xF5, 0x5C, 0x1A, 0x63, 0x12, 0x58, 0xD6, 0x9C, 0xF7, 0xA2, 0xDE, 0xF9,
            0xDE, 0x14, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x10,
        ];
        let mut small = [0_u8; 32];
        small[0] = 0x9F;
        let mut max_low = [0xFF_u8; 32];
        max_low[31] = 0x0F;
        for bytes in [[0_u8; 32], small, order_minus_one, max_low] {
            let scalar = CanonicalScalar::decode(&bytes).unwrap();
            let expected = mul_base(&scalar);
            let mut output = Edwards25519::IDENTITY;
            let mut selected = AffineNiels::IDENTITY;
            let mut completed = Completed::ZERO;
            let mut representative = [0_u8; scalar::ENCODED_BYTES];
            scalar.select_negated(takes_negated(&scalar), &mut representative);
            let mut digits = [0_i8; DIGIT_COUNT];
            signed_radix16(&representative, &mut digits);
            accumulate_16_rows(packed_table, &digits, &mut selected, &mut completed, &mut output);
            let negated_x = arithmetic::neg(&output.x);
            let negated_t = arithmetic::neg(&output.t);
            let use_negated = takes_negated(&scalar);
            arithmetic::conditional_assign(&negated_x, use_negated, &mut output.x);
            arithmetic::conditional_assign(&negated_t, use_negated, &mut output.t);
            assert_eq!(output.encode(), expected.encode());
        }
    }
}
