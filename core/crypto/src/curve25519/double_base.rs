//! Variable-time computation of `a * B + b * P` for public scalars, as
//! signature verification needs it.
//!
//! Both scalars are written in non-adjacent form: the scalar of the base
//! point with windows of 8 bits against the table of its odd multiples, the
//! other with windows of 5 bits against eight odd multiples of `P`.

use crate::curve25519::base_table;
use crate::curve25519::coordinates::{self, AffineNiels, Completed, Projective, ProjectiveNiels};
use crate::curve25519::edwards::Edwards25519;
use crate::curve25519::scalar::{self, CanonicalScalar};

/// Digits of a scalar in non-adjacent form: one per bit.
const DIGIT_COUNT: usize = 256;

/// Window of the non-adjacent form of the base point's scalar (`w = 6` on 32-bit, `w = 8` on 64-bit).
const BASE_WINDOW_BITS: u16 = if cfg!(target_pointer_width = "32") { 6 } else { 8 };

/// Window of the non-adjacent form of the other scalar.
const POINT_WINDOW_BITS: u16 = 5;

/// Odd multiples of `P`: 1, 3, ..., 15, the reach of a 5-bit window.
const POINT_MULTIPLES: usize = 8;

/// Bits of a byte, the widest admitted window.
const BYTE_BITS: u16 = 8;

/// Shifts a bit position to the byte that holds it.
const BYTE_INDEX_SHIFT: u32 = 3;

/// Selects the bit within that byte.
const BYTE_BIT_MASK: u8 = 7;

/// Returns `base_scalar * B + point_scalar * point`, in time that depends
/// on both scalars.
pub(crate) fn mul_double_base_vartime(
    base_scalar: &CanonicalScalar,
    point: &Edwards25519,
    point_scalar: &CanonicalScalar,
) -> Edwards25519 {
    let mut multiples = [const { ProjectiveNiels::IDENTITY }; POINT_MULTIPLES];
    odd_multiples(point, &mut multiples);
    let mut base_digits = [0_i8; DIGIT_COUNT];
    non_adjacent_form::<BASE_WINDOW_BITS>(base_scalar, &mut base_digits);
    let mut point_digits = [0_i8; DIGIT_COUNT];
    non_adjacent_form::<POINT_WINDOW_BITS>(point_scalar, &mut point_digits);
    let mut sum = Projective::IDENTITY;
    let mut completed = Completed::ZERO;
    let mut extended = Edwards25519::IDENTITY;
    // reason: both forms hold 256 digits, one per bit of a scalar.
    let digits = base_digits.iter().zip(point_digits.iter()).rev();
    for (base_digit, point_digit) in digits.skip_while(|(base, other)| **base == 0 && **other == 0)
    {
        sum.double_into(&mut completed);
        add_base_multiple(*base_digit, &mut extended, &mut completed);
        add_point_multiple(&multiples, *point_digit, &mut extended, &mut completed);
        completed.write_projective(&mut sum);
    }
    sum.to_extended()
}

/// Adds `digit` times the base point to `completed`, for an odd or a zero digit.
fn add_base_multiple(digit: i8, extended: &mut Edwards25519, completed: &mut Completed) {
    if digit == 0 {
        return;
    }
    completed.write_extended(extended);
    if cfg!(target_pointer_width = "32") {
        let mut unpacked = AffineNiels::IDENTITY;
        odd_multiple(&base_table::BASE_POINT_ODD_PACKED, digit).unpack_into(&mut unpacked);
        if digit < 0 {
            unpacked.sub_from_into(extended, completed);
        } else {
            unpacked.add_to_into(extended, completed);
        }
    } else {
        let entry = odd_multiple(&base_table::BASE_POINT_ODD, digit);
        if digit < 0 {
            entry.sub_from_into(extended, completed);
        } else {
            entry.add_to_into(extended, completed);
        }
    }
}

/// Adds `digit` times the point of `multiples` to `completed`, for an odd or a zero digit of a
/// window of 5 bits.
fn add_point_multiple(
    multiples: &[ProjectiveNiels; POINT_MULTIPLES],
    digit: i8,
    extended: &mut Edwards25519,
    completed: &mut Completed,
) {
    if digit == 0 {
        return;
    }
    completed.write_extended(extended);
    let entry = odd_multiple(multiples, digit);
    if digit < 0 {
        entry.sub_from_into(extended, completed);
    } else {
        entry.add_to_into(extended, completed);
    }
}

/// Writes `point`, `3 * point`, ..., `15 * point` in Niels form to `multiples`.
fn odd_multiples(point: &Edwards25519, multiples: &mut [ProjectiveNiels; POINT_MULTIPLES]) {
    let mut step = point.clone();
    coordinates::double_repeated(1, &mut step);
    let [first, rest @ ..] = multiples;
    *first = ProjectiveNiels::from_point(point);
    let mut prior: &ProjectiveNiels = first;
    let mut completed = Completed::ZERO;
    let mut extended = Edwards25519::IDENTITY;
    for multiple in rest {
        prior.add_to_into(&step, &mut completed);
        completed.write_extended(&mut extended);
        *multiple = ProjectiveNiels::from_point(&extended);
        prior = multiple;
    }
}

/// Returns the entry of `table` for the odd `digit`: entry j holds
/// `2j + 1` times the point, so `digit` selects entry `|digit| / 2`.
///
/// A digit of a window of w bits is below 2^(w-1) in magnitude, and the
/// table holds 2^(w-2) entries, a power of two: the mask leaves the index of
/// every such digit as it is.
fn odd_multiple<T, const N: usize>(table: &[T; N], digit: i8) -> &T {
    const { assert!(N.is_power_of_two(), "a table of odd multiples holds a power of two entries") };
    let index = usize::from(digit.unsigned_abs() >> 1_u32) & N.wrapping_sub(1);
    let Some(entry) = table.get(index) else {
        unreachable!("the mask keeps the index below the length of the table")
    };
    entry
}

/// Writes the digits of `scalar` in non-adjacent form with windows of
/// `WIDTH_BITS` bits to `digits`, which hold zeros: every nonzero digit odd
/// and below 2^(WIDTH_BITS-1) in magnitude, and followed by at least
/// `WIDTH_BITS - 1` zeros.
fn non_adjacent_form<const WIDTH_BITS: u16>(
    scalar: &CanonicalScalar,
    digits: &mut [i8; DIGIT_COUNT],
) {
    const { assert!(WIDTH_BITS <= BYTE_BITS, "two bytes supply a window of up to eight bits") };
    let loaded: &[u8; scalar::ENCODED_BYTES] = scalar.expose_secret();
    let width = 1_u16 << WIDTH_BITS;
    let mask = width.wrapping_sub(1);
    let half = width >> 1_u32;
    let mut position: usize = 0;
    let mut carry: u16 = 0;
    // Bound: position advances by at least 1 each pass and stops at DIGIT_COUNT.
    while let Some(digit) = digits.get_mut(position) {
        let [position_low, ..] = position.to_le_bytes();
        let byte_index = usize::from(position_low >> BYTE_INDEX_SHIFT);
        let low = loaded.get(byte_index).copied().unwrap_or(0);
        let high = loaded.get(byte_index.saturating_add(1)).copied().unwrap_or(0);
        let bits =
            u16::from_le_bytes([low, high]).unbounded_shr(u32::from(position_low & BYTE_BIT_MASK));
        let window = carry.wrapping_add(bits & mask);
        if window & 1 == 0 {
            position = position.wrapping_add(1);
            continue;
        }
        carry = u16::from(window >= half);
        let [value, ..] = window.wrapping_sub(carry << WIDTH_BITS).to_le_bytes();
        *digit = value.cast_signed();
        position = position.wrapping_add(usize::from(WIDTH_BITS));
    }
}
