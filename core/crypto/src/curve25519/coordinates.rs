//! The point formulas of extended coordinates, and the forms a point takes
//! between the steps of a scalar multiplication: projective, completed, and
//! the two Niels forms that an addition reads.
//!
//! Every function runs inside a data-independent timing mode that its
//! caller holds, and wipes the temporaries it derives from its operands.

use bittensor_timing::Choice;
use zeroize::{Zeroize, Zeroizing};

use crate::curve25519::edwards::Edwards25519;
use crate::curve25519::field::{self, FieldElement, FieldScratch, arithmetic, limbs32};

/// Field elements that [`add`] keeps.
const ADDITION_TEMPORARIES: usize = 8;

/// Field elements that one doubling of [`double_repeated`] keeps.
const DOUBLING_TEMPORARIES: usize = 5;

/// Field elements that one point doubling or Niels addition keeps.
const POINT_STEP_TEMPORARIES: usize = 4;

/// Coordinates of a completed point.
const COMPLETED_COORDINATES: usize = 4;

/// Coordinates of an affine Niels point.
const AFFINE_NIELS_COORDINATES: usize = 3;

/// Coordinates of a projective Niels point.
const PROJECTIVE_NIELS_COORDINATES: usize = 4;

const _: () = assert!(
    size_of::<AffineNiels>() == AFFINE_NIELS_COORDINATES * size_of::<FieldElement>(),
    "an affine Niels point is its three contiguous field elements",
);

const _: () = assert!(
    size_of::<PackedAffineNiels>()
        == AFFINE_NIELS_COORDINATES * limbs32::PACKED_WORDS * size_of::<u32>(),
    "a packed affine Niels point occupies 96 bytes",
);

/// A point (X : Y : Z) with x = X/Z and y = Y/Z.
#[derive(Debug, Clone)]
#[expect(clippy::min_ident_chars, reason = "x, y and z are the projective coordinates X, Y and Z")]
pub(crate) struct Projective {
    /// X.
    x: FieldElement,
    /// Y.
    y: FieldElement,
    /// Z.
    z: FieldElement,
}

impl Projective {
    /// The identity (0 : 1 : 1).
    pub(crate) const IDENTITY: Self =
        Self { x: FieldElement::ZERO, y: FieldElement::ONE, z: FieldElement::ONE };

    /// Writes twice the point, in completed form, into `output`.
    // reason: barrier keeping 1 out-of-line 160-byte doubling body with inlined field additions
    // and subtractions. Only public double-base verification calls this.
    #[inline(never)]
    pub(crate) fn double_into(&self, output: &mut Completed) {
        let mut scratch = FieldScratch::<POINT_STEP_TEMPORARIES>::ZERO;
        let [x_squared, y_squared, z_squared_doubled, sum_squared] = scratch.elements_mut();
        let [out_x, out_y, out_z, out_t] = &mut output.coordinates;
        *x_squared = arithmetic::square(&self.x);
        *y_squared = arithmetic::square(&self.y);
        *z_squared_doubled = arithmetic::square_double(&self.z);
        arithmetic::add_into(&self.x, &self.y, sum_squared);
        *sum_squared = arithmetic::square(sum_squared);
        arithmetic::add_into(y_squared, x_squared, out_y);
        arithmetic::sub_into(y_squared, x_squared, out_z);
        arithmetic::sub_into(sum_squared, out_y, out_x);
        arithmetic::sub_into(z_squared_doubled, out_z, out_t);
    }

    /// Returns the point in extended coordinates.
    pub(crate) fn to_extended(&self) -> Edwards25519 {
        Edwards25519 {
            x: arithmetic::mul(&self.x, &self.z),
            y: arithmetic::mul(&self.y, &self.z),
            z: arithmetic::square(&self.z),
            t: arithmetic::mul(&self.x, &self.y),
        }
    }
}

impl Zeroize for Projective {
    // laws: unverified -- iterates or splits byte slices via core::slice
    fn zeroize(&mut self) {
        self.x.zeroize();
        self.y.zeroize();
        self.z.zeroize();
    }
}

/// A point ((X : Z), (Y : T)) with x = X/Z and y = Y/T, as an addition or a
/// doubling leaves it.
#[derive(Debug, Clone)]
pub(crate) struct Completed {
    /// The four coordinates: `[X, Y, Z, T]`.
    coordinates: [FieldElement; COMPLETED_COORDINATES],
}

impl Completed {
    /// All-zero placeholder to be overwritten in place.
    pub(crate) const ZERO: Self = Self { coordinates: [FieldElement::ZERO; COMPLETED_COORDINATES] };

    /// Writes the point in projective coordinates.
    pub(crate) fn write_projective(&self, point: &mut Projective) {
        let [coord_x, coord_y, coord_z, coord_t] = &self.coordinates;
        point.x = arithmetic::mul(coord_x, coord_t);
        point.y = arithmetic::mul(coord_y, coord_z);
        point.z = arithmetic::mul(coord_z, coord_t);
    }

    /// Writes the point in extended coordinates.
    pub(crate) fn write_extended(&self, point: &mut Edwards25519) {
        let [coord_x, coord_y, coord_z, coord_t] = &self.coordinates;
        point.x = arithmetic::mul(coord_x, coord_t);
        point.y = arithmetic::mul(coord_y, coord_z);
        point.z = arithmetic::mul(coord_z, coord_t);
        point.t = arithmetic::mul(coord_x, coord_y);
    }
}

impl Zeroize for Completed {
    // laws: unverified -- iterates or splits byte slices via core::slice
    fn zeroize(&mut self) {
        FieldElement::wipe_slice(&mut self.coordinates);
    }
}

/// An affine point (x, y) as y + x, y - x and 2dxy: the form of a table
/// entry.
#[derive(Debug, Clone)]
#[repr(C)]
pub(crate) struct AffineNiels {
    /// The three coordinates: `[y + x, y - x, 2dxy]`.
    coordinates: [FieldElement; AFFINE_NIELS_COORDINATES],
}

impl AffineNiels {
    /// The identity: y + x = 1, y - x = 1, 2dxy = 0.
    pub(crate) const IDENTITY: Self =
        Self { coordinates: [FieldElement::ONE, FieldElement::ONE, FieldElement::ZERO] };

    /// Returns the entry of the limbs of y + x, y - x and 2dxy.
    pub(crate) const fn from_limbs(
        limbs: &[[u64; field::RADIX51_LIMB_COUNT]; AFFINE_NIELS_COORDINATES],
    ) -> Self {
        let [y_plus_x, y_minus_x, xy2d] = limbs;
        Self {
            coordinates: [
                FieldElement::from_radix51(y_plus_x),
                FieldElement::from_radix51(y_minus_x),
                FieldElement::from_radix51(xy2d),
            ],
        }
    }

    /// Writes `point` plus this entry, in completed form, into `output`.
    // reason: barrier keeping 1 out-of-line 160-byte addition body with inlined field additions
    // and subtractions and a single scratch wipe.
    #[inline(never)]
    pub(crate) fn add_to_into(&self, point: &Edwards25519, output: &mut Completed) {
        let [y_plus_x, y_minus_x, xy2d] = &self.coordinates;
        let [out_x, out_y, out_z, out_t] = &mut output.coordinates;
        let mut scratch = Zeroizing::new(FieldScratch::<POINT_STEP_TEMPORARIES>::ZERO);
        let [plus, minus, cross, doubled_z] = scratch.elements_mut();
        arithmetic::add_into(&point.y, &point.x, plus);
        *plus = arithmetic::mul(plus, y_plus_x);
        arithmetic::sub_into(&point.y, &point.x, minus);
        *minus = arithmetic::mul(minus, y_minus_x);
        *cross = arithmetic::mul(&point.t, xy2d);
        arithmetic::add_into(&point.z, &point.z, doubled_z);
        arithmetic::sub_into(plus, minus, out_x);
        arithmetic::add_into(plus, minus, out_y);
        arithmetic::add_into(doubled_z, cross, out_z);
        arithmetic::sub_into(doubled_z, cross, out_t);
    }

    /// Writes `point` minus this entry, in completed form, into `output`, without copying or
    /// negating the table entry. Used only by public double-base verification.
    // reason: barrier keeping 1 out-of-line 160-byte subtraction body for double-base verification.
    #[inline(never)]
    pub(crate) fn sub_from_into(&self, point: &Edwards25519, output: &mut Completed) {
        let [y_plus_x, y_minus_x, xy2d] = &self.coordinates;
        let [out_x, out_y, out_z, out_t] = &mut output.coordinates;
        let mut scratch = FieldScratch::<POINT_STEP_TEMPORARIES>::ZERO;
        let [plus, minus, cross, doubled_z] = scratch.elements_mut();
        arithmetic::add_into(&point.y, &point.x, plus);
        *plus = arithmetic::mul(plus, y_minus_x);
        arithmetic::sub_into(&point.y, &point.x, minus);
        *minus = arithmetic::mul(minus, y_plus_x);
        *cross = arithmetic::mul(&point.t, xy2d);
        arithmetic::add_into(&point.z, &point.z, doubled_z);
        arithmetic::sub_into(plus, minus, out_x);
        arithmetic::add_into(plus, minus, out_y);
        arithmetic::sub_into(doubled_z, cross, out_z);
        arithmetic::add_into(doubled_z, cross, out_t);
    }

    /// Resets the entry to the identity in place.
    pub(crate) const fn reset_identity(&mut self) {
        self.coordinates = [FieldElement::ONE, FieldElement::ONE, FieldElement::ZERO];
    }

    /// Negates the entry in place when `choice` is 1, without a branch or an
    /// address that depends on `choice`.
    pub(crate) fn conditional_negate(&mut self, choice: Choice) {
        let [y_plus_x, y_minus_x, xy2d] = &mut self.coordinates;
        arithmetic::conditional_swap(y_plus_x, y_minus_x, choice);
        let negated = Zeroizing::new(arithmetic::neg(xy2d));
        arithmetic::conditional_assign(&negated, choice, xy2d);
    }

    /// Replaces the entry by `other` when `choice` is 1, without a branch or
    /// an address that depends on `choice`.
    pub(crate) fn conditional_assign(&mut self, other: &Self, choice: Choice) {
        arithmetic::conditional_assign_slice(&other.coordinates, choice, &mut self.coordinates);
    }
}

impl Zeroize for AffineNiels {
    // laws: unverified -- iterates or splits byte slices via core::slice
    fn zeroize(&mut self) {
        FieldElement::wipe_slice(&mut self.coordinates);
    }
}

/// Compact 96-byte canonical `[u32; 8]` representation of an [`AffineNiels`] table entry used on
/// 32-bit targets to reduce base-point ROM by 20% per entry.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub(crate) struct PackedAffineNiels {
    /// Canonical little-endian `[u32; 8]` words of `[y + x, y - x, 2dxy]`.
    coordinates: [[u32; limbs32::PACKED_WORDS]; AFFINE_NIELS_COORDINATES],
}

impl PackedAffineNiels {
    /// The identity: `y + x = 1`, `y - x = 1`, `2dxy = 0`.
    pub(crate) const IDENTITY: Self = Self {
        coordinates: [
            [1, 0, 0, 0, 0, 0, 0, 0],
            [1, 0, 0, 0, 0, 0, 0, 0],
            [0; limbs32::PACKED_WORDS],
        ],
    };

    /// Packs five 51-bit limbs per coordinate into canonical `[u32; 8]` words at compile time.
    pub(crate) const fn from_limbs(
        limbs: &[[u64; field::RADIX51_LIMB_COUNT]; AFFINE_NIELS_COORDINATES],
    ) -> Self {
        let [y_plus_x, y_minus_x, xy2d] = limbs;
        Self {
            coordinates: [
                limbs32::pack_radix51(y_plus_x),
                limbs32::pack_radix51(y_minus_x),
                limbs32::pack_radix51(xy2d),
            ],
        }
    }

    /// Unpacks the three canonical coordinates into an [`AffineNiels`].
    #[cfg(target_pointer_width = "32")]
    pub(crate) fn unpack_into(&self, target: &mut AffineNiels) {
        let [p0, p1, p2] = &self.coordinates;
        let [t0, t1, t2] = &mut target.coordinates;
        t0.limbs = limbs32::from_packed_words(p0);
        t1.limbs = limbs32::from_packed_words(p1);
        t2.limbs = limbs32::from_packed_words(p2);
    }

    /// Unpacks the three canonical coordinates into an [`AffineNiels`].
    #[cfg(not(target_pointer_width = "32"))]
    pub(crate) fn unpack_into(&self, target: &mut AffineNiels) {
        // reason: both packed and unpacked points hold three coordinates by their types.
        for (packed, slot) in self.coordinates.iter().zip(&mut target.coordinates) {
            let [w0, w1, w2, w3, w4, w5, w6, w7] = *packed;
            let words = [
                u64::from(w0) | (u64::from(w1) << u32::BITS),
                u64::from(w2) | (u64::from(w3) << u32::BITS),
                u64::from(w4) | (u64::from(w5) << u32::BITS),
                u64::from(w6) | (u64::from(w7) << u32::BITS),
            ];
            slot.limbs =
                <[u64; field::RADIX51_LIMB_COUNT] as field::FieldCodec>::from_canonical_words(
                    &words,
                );
        }
    }

    /// Replaces `self` by `other` when `choice` is 1, without branching.
    pub(crate) fn conditional_assign(&mut self, other: &Self, choice: Choice) {
        let mask = u32::from(bittensor_timing::opaque(choice.get())).wrapping_neg();
        // reason: both packed points hold three coordinates of eight 32-bit words.
        for (target_coord, source_coord) in self.coordinates.iter_mut().zip(&other.coordinates) {
            // reason: both coordinates hold `PACKED_WORDS` 32-bit words by their types.
            for (target_word, source_word) in target_coord.iter_mut().zip(source_coord) {
                *target_word ^= mask & (*target_word ^ *source_word);
            }
        }
    }
}

impl Zeroize for PackedAffineNiels {
    // laws: unverified -- iterates or splits byte slices via core::slice
    fn zeroize(&mut self) {
        crate::wipe::u32s(self.coordinates.as_flattened_mut());
    }
}

/// A point (X : Y : Z : T) as Y + X, Y - X, Z and 2dT: the form of a
/// multiple of a variable point.
#[derive(Debug, Clone)]
pub(crate) struct ProjectiveNiels {
    /// The four coordinates: `[Y + X, Y - X, Z, 2dT]`.
    coordinates: [FieldElement; PROJECTIVE_NIELS_COORDINATES],
}

impl ProjectiveNiels {
    /// The identity: Y + X = 1, Y - X = 1, Z = 1, 2dT = 0.
    pub(crate) const IDENTITY: Self = Self {
        coordinates: [FieldElement::ONE, FieldElement::ONE, FieldElement::ONE, FieldElement::ZERO],
    };

    /// Returns the Niels form of `point`.
    pub(crate) fn from_point(point: &Edwards25519) -> Self {
        Self {
            coordinates: [
                arithmetic::add(&point.y, &point.x),
                arithmetic::sub(&point.y, &point.x),
                point.z,
                arithmetic::mul(&point.t, &FieldElement::EDWARDS_D2),
            ],
        }
    }

    /// Writes `point` plus this point, in completed form, into `output`.
    // reason: barrier keeping 1 out-of-line 160-byte addition body for double-base verification.
    #[inline(never)]
    pub(crate) fn add_to_into(&self, point: &Edwards25519, output: &mut Completed) {
        let [y_plus_x, y_minus_x, coord_z, t2d] = &self.coordinates;
        let [out_x, out_y, out_z, out_t] = &mut output.coordinates;
        let mut scratch = FieldScratch::<POINT_STEP_TEMPORARIES>::ZERO;
        let [plus, minus, cross, doubled_z] = scratch.elements_mut();
        arithmetic::add_into(&point.y, &point.x, plus);
        *plus = arithmetic::mul(plus, y_plus_x);
        arithmetic::sub_into(&point.y, &point.x, minus);
        *minus = arithmetic::mul(minus, y_minus_x);
        *cross = arithmetic::mul(&point.t, t2d);
        *doubled_z = arithmetic::mul(&point.z, coord_z);
        *doubled_z = arithmetic::add_inner(doubled_z, doubled_z);
        arithmetic::sub_into(plus, minus, out_x);
        arithmetic::add_into(plus, minus, out_y);
        arithmetic::add_into(doubled_z, cross, out_z);
        arithmetic::sub_into(doubled_z, cross, out_t);
    }

    /// Writes `point` minus this point, in completed form, into `output`, without copying or
    /// negating the entry. Used only by public double-base verification.
    // reason: barrier keeping 1 out-of-line 160-byte subtraction body for double-base verification.
    #[inline(never)]
    pub(crate) fn sub_from_into(&self, point: &Edwards25519, output: &mut Completed) {
        let [y_plus_x, y_minus_x, coord_z, t2d] = &self.coordinates;
        let [out_x, out_y, out_z, out_t] = &mut output.coordinates;
        let mut scratch = FieldScratch::<POINT_STEP_TEMPORARIES>::ZERO;
        let [plus, minus, cross, doubled_z] = scratch.elements_mut();
        arithmetic::add_into(&point.y, &point.x, plus);
        *plus = arithmetic::mul(plus, y_minus_x);
        arithmetic::sub_into(&point.y, &point.x, minus);
        *minus = arithmetic::mul(minus, y_plus_x);
        *cross = arithmetic::mul(&point.t, t2d);
        *doubled_z = arithmetic::mul(&point.z, coord_z);
        *doubled_z = arithmetic::add_inner(doubled_z, doubled_z);
        arithmetic::sub_into(plus, minus, out_x);
        arithmetic::add_into(plus, minus, out_y);
        arithmetic::sub_into(doubled_z, cross, out_z);
        arithmetic::add_into(doubled_z, cross, out_t);
    }
}

impl Zeroize for ProjectiveNiels {
    // laws: unverified -- iterates or splits byte slices via core::slice
    fn zeroize(&mut self) {
        FieldElement::wipe_slice(&mut self.coordinates);
    }
}

/// Returns the sum of `left` and `right` by the complete addition law
/// add-2008-hwcd-3 of Hisil, Wong, Carter and Dawson, whose letters the
/// temporaries keep.
#[expect(
    clippy::min_ident_chars,
    clippy::many_single_char_names,
    reason = "a to h are the temporaries of add-2008-hwcd-3"
)]
pub(crate) fn add(left: &Edwards25519, right: &Edwards25519) -> Edwards25519 {
    // One wiped set of temporaries; a slot is reused once its first value is spent.
    let mut scratch = Zeroizing::new(FieldScratch::<ADDITION_TEMPORARIES>::ZERO);
    let [a, b, c, d, e, f, g, h] = scratch.elements_mut();
    arithmetic::sub_into(&left.y, &left.x, e);
    arithmetic::sub_into(&right.y, &right.x, f);
    *a = arithmetic::mul(e, f);
    arithmetic::add_into(&left.x, &left.y, e);
    arithmetic::add_into(&right.x, &right.y, f);
    *b = arithmetic::mul(e, f);
    *e = arithmetic::mul(&left.t, &right.t);
    *c = arithmetic::mul(e, &FieldElement::EDWARDS_D2);
    *e = arithmetic::mul(&left.z, &right.z);
    arithmetic::add_into(e, e, d);
    arithmetic::sub_into(b, a, e);
    arithmetic::add_into(b, a, h);
    arithmetic::add_into(d, c, g);
    arithmetic::sub_into(d, c, f);
    Edwards25519 {
        x: arithmetic::mul(e, f),
        y: arithmetic::mul(h, g),
        z: arithmetic::mul(g, f),
        t: arithmetic::mul(e, h),
    }
}

/// Adds `entry` to `point`, in place, using `completed` as caller-wiped scratch.
pub(crate) fn add_affine_niels(
    entry: &AffineNiels,
    point: &mut Edwards25519,
    completed: &mut Completed,
) {
    entry.add_to_into(point, completed);
    completed.write_extended(point);
}

/// Returns `-point`: x and xy negated.
pub(crate) fn neg(point: &Edwards25519) -> Edwards25519 {
    Edwards25519 {
        x: arithmetic::neg(&point.x),
        y: point.y,
        z: point.z,
        t: arithmetic::neg(&point.t),
    }
}

/// Doubles `output` `doublings` times, at least once, in place, by dbl-2008-hwcd for a = -1, the
/// coordinates scaled by -1.
// reason: barrier keeping 1 out-of-line 200-byte doubling loop with a single scratch wipe.
#[inline(never)]
pub(crate) fn double_repeated(doublings: u32, output: &mut Edwards25519) {
    // One wiped set of temporaries, reused by every doubling: (X + Y)^2; X^2, then 2XY; Y^2 + X^2;
    // Y^2, then Y^2 - X^2; and 2Z^2 - (Y^2 - X^2).
    let mut scratch = Zeroizing::new(FieldScratch::<DOUBLING_TEMPORARIES>::ZERO);
    let [sum_squared, cross, squares_sum, squares_difference, scale] = scratch.elements_mut();
    for _ in 0..doublings {
        arithmetic::add_into(&output.x, &output.y, sum_squared);
        *sum_squared = arithmetic::square(sum_squared);
        *cross = arithmetic::square(&output.x);
        *squares_difference = arithmetic::square(&output.y);
        arithmetic::add_into(squares_difference, cross, squares_sum);
        *squares_difference = arithmetic::sub_inner(squares_difference, cross);
        arithmetic::sub_into(sum_squared, squares_sum, cross);
        *scale = arithmetic::square_double(&output.z);
        *scale = arithmetic::sub_inner(scale, squares_difference);
        output.x = arithmetic::mul(cross, scale);
        output.y = arithmetic::mul(squares_sum, squares_difference);
        output.z = arithmetic::mul(squares_difference, scale);
    }
    output.t = arithmetic::mul(cross, squares_sum);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::curve25519::{base_table, fixed_base};

    /// Returns the negated point: y + x and y - x swapped, 2dxy negated.
    fn neg_affine_niels(entry: &AffineNiels) -> AffineNiels {
        let [y_plus_x, y_minus_x, xy2d] = &entry.coordinates;
        AffineNiels { coordinates: [*y_minus_x, *y_plus_x, arithmetic::neg(xy2d)] }
    }

    /// Returns the affine Niels form of `point`, as the tables were computed.
    fn from_point(point: &Edwards25519) -> AffineNiels {
        let inverse = arithmetic::invert(&point.z);
        let affine_x = arithmetic::mul(&point.x, &inverse);
        let affine_y = arithmetic::mul(&point.y, &inverse);
        let product = arithmetic::mul(&affine_x, &affine_y);
        AffineNiels {
            coordinates: [
                arithmetic::add(&affine_y, &affine_x),
                arithmetic::sub(&affine_y, &affine_x),
                arithmetic::mul(&product, &FieldElement::EDWARDS_D2),
            ],
        }
    }

    /// Returns the limbs of the three coordinates of `entry`.
    fn limbs(entry: &AffineNiels) -> [[u64; 5]; 3] {
        let [y_plus_x, y_minus_x, xy2d] = &entry.coordinates;
        [y_plus_x.limbs, y_minus_x.limbs, xy2d.limbs]
    }

    #[test]
    fn both_tables_are_the_multiples_of_the_rfc_8032_base_point() {
        let mut row_point = Edwards25519::BASE_POINT;
        for row in &base_table::BASE_POINT_RADIX16 {
            let mut multiple = row_point.clone();
            for entry in row {
                assert_eq!(limbs(&from_point(&multiple)), limbs(entry));
                multiple = add(&multiple, &row_point);
            }
            double_repeated(8, &mut row_point);
        }
        let mut odd_point = Edwards25519::BASE_POINT;
        let mut odd_step = Edwards25519::BASE_POINT;
        double_repeated(1, &mut odd_step);
        for (index, entry) in base_table::BASE_POINT_ODD.iter().enumerate() {
            let expected = if index < 4 {
                base_table::BASE_POINT_RADIX16[0][index * 2].clone()
            } else {
                from_point(&odd_point)
            };
            assert_eq!(limbs(&expected), limbs(entry), "odd multiple {index}");
            let [_, _, computed_xy2d] = &from_point(&odd_point).coordinates;
            let [_, _, table_xy2d] = &entry.coordinates;
            assert!(arithmetic::is_equivalent(computed_xy2d, table_xy2d));
            odd_point = add(&odd_point, &odd_step);
        }
        // Verify packed 32-bit tables (16 even rows + 16 odd multiples) match canonical field values.
        let packed_radix16 = &base_table::BASE_POINT_RADIX16_PACKED;
        for (row_index, packed_row) in packed_radix16.iter().enumerate() {
            for (col_index, packed_entry) in packed_row.iter().enumerate() {
                let mut unpacked = AffineNiels::IDENTITY;
                packed_entry.unpack_into(&mut unpacked);
                for (got, want) in unpacked
                    .coordinates
                    .iter()
                    .zip(&base_table::BASE_POINT_RADIX16[row_index * 2][col_index].coordinates)
                {
                    assert!(
                        arithmetic::is_equivalent(got, want),
                        "packed row {row_index} col {col_index}"
                    );
                }
            }
        }
        let packed_odd = &base_table::BASE_POINT_ODD_PACKED;
        for (index, packed_entry) in packed_odd.iter().enumerate() {
            let mut unpacked = AffineNiels::IDENTITY;
            packed_entry.unpack_into(&mut unpacked);
            for (got, want) in
                unpacked.coordinates.iter().zip(&base_table::BASE_POINT_ODD[index].coordinates)
            {
                assert!(arithmetic::is_equivalent(got, want), "packed odd {index}");
            }
        }
    }

    #[test]
    fn conditional_assignment_keeps_or_replaces_every_coordinate() {
        let first = &base_table::BASE_POINT_RADIX16[0][0];
        let second = &base_table::BASE_POINT_RADIX16[0][1];
        for (choice, expected) in [(0, second), (1, first)] {
            let mut selected = second.clone();
            selected.conditional_assign(first, Choice::from_low_bit(choice));
            assert_eq!(limbs(&selected), limbs(expected));
            let copy = selected.clone();
            selected.conditional_assign(&copy, Choice::from_low_bit(choice));
            assert_eq!(limbs(&selected), limbs(expected));
        }
    }

    #[test]
    fn window_selection_gives_every_signed_digit_of_every_row() {
        for row in &base_table::BASE_POINT_RADIX16 {
            for digit in -8_i8..=8 {
                let magnitude = usize::from(digit.unsigned_abs());
                let expected = match magnitude {
                    0 => AffineNiels::IDENTITY,
                    _ if digit < 0 => neg_affine_niels(&row[magnitude - 1]),
                    _ => row[magnitude - 1].clone(),
                };
                let mut selected = AffineNiels::IDENTITY;
                fixed_base::select_window(row, digit, &mut selected);
                assert_eq!(limbs(&selected), limbs(&expected), "{digit}");
            }
        }
    }
}
