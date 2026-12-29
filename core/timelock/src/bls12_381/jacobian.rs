//! Points of a short Weierstrass curve y^2 = x^3 + b in Jacobian coordinates
//! over Fp or Fp2, with the secret scalar multiplications of G2.

use core::fmt;

use bittensor_timing::{Choice, DataIndependentTiming};
use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::bls12_381::field::{self, Fr, InverseError, montgomery};
use crate::wipe;

mod scalar;

/// Elements of Fp or Fp2 in the scratch of a scalar multiplication.
pub const SCALAR_VALUES: usize = 16;

/// Elements of Fp or Fp2 that an affine conversion takes from the front of the scratch.
pub const AFFINE_VALUES: usize = 6;

/// Points of a basis, and base-x digits of a scalar: one digit for each point.
pub const BASIS_LEN: usize = 4;

/// Entries of a table of the subset sums of the basis.
pub const TABLE_LEN: usize = 1 << BASIS_LEN;

/// Nonzero subset-sum entries stored in the scratch table (indices 1..=15).
pub(crate) const NONZERO_TABLE_LEN: usize = TABLE_LEN - 1;

/// Subset-sum entries computed by addition from the four basis points (indices 3, 5..7, 9..15).
pub(crate) const SUM_SLOTS: usize = NONZERO_TABLE_LEN - BASIS_LEN;

/// Points in the scratch: the accumulator and the doubled point.
const SCRATCH_POINTS: usize = 2;

/// Extra `Z` slots needed alongside `points` (6) and `selected` (2) to hold all 11 sum `Z`s.
const EXTRA_Z_SLOTS: usize = SUM_SLOTS - (SCRATCH_POINTS * 3 + 2);

/// Internal field elements in `ScalarScratch` (11 prefix products, 7 mixed-add, 6 affine).
pub(crate) const INTERNAL_VALUES: usize = SUM_SLOTS;

/// Field temporaries used by `add_mixed_homogeneous_secret` and `double_homogeneous_secret`.
pub(crate) const MIXED_ADD_VALUES: usize = 7;

/// Selection conditions in the scratch.
const CONDITIONS: usize = 4;

/// Windows of a scalar multiplication: one bit of each of four 64-bit columns per window.
const WINDOWS: u32 = 64;

/// A coordinate field of a curve: Fp for G1 and Fp2 for G2.
pub trait Coordinate:
    Arithmetic + PublicField + TimingArithmetic + SecretField + Copy + Zeroize + fmt::Debug
{
}

/// The arithmetic of a coordinate field of a curve: Fp for G1 and Fp2 for G2.
pub trait Arithmetic: Sized {
    /// The additive identity.
    const ZERO: Self;
    /// The multiplicative identity.
    const ONE: Self;
    /// Returns `self + other`.
    #[must_use]
    fn add(&self, other: &Self) -> Self;
    /// Returns `self - other`.
    #[must_use]
    fn sub(&self, other: &Self) -> Self;
    /// Returns `-self`.
    #[must_use]
    fn neg(&self) -> Self;
    /// Returns `self * other`.
    #[must_use]
    fn mul(&self, other: &Self) -> Self;
    /// Returns `self^2`.
    #[must_use]
    fn square(&self) -> Self;
}

/// The comparison, inversion and selection of a public element of a coordinate field.
pub trait PublicField: Sized {
    /// Returns whether two elements are equal.
    #[must_use]
    fn eql(&self, other: &Self) -> bool;
    /// Returns whether the element is zero.
    #[must_use]
    fn is_zero(&self) -> bool;
    /// Returns the inverse of a public element.
    fn inverse(&self) -> Result<Self, InverseError>;
    /// Returns `selected` when `choice` is 1 and `other` when it is 0, with no branch.
    #[must_use]
    fn select(choice: Choice, selected: &Self, other: &Self) -> Self;
}

/// The arithmetic of a coordinate field for a caller that holds the timing mode.
pub trait TimingArithmetic: Sized {
    /// `add` for a caller that holds the timing mode.
    #[must_use]
    fn add_in_timing(&self, other: &Self) -> Self;
    /// `sub` for a caller that holds the timing mode.
    #[must_use]
    fn sub_in_timing(&self, other: &Self) -> Self;
    /// `mul` for a caller that holds the timing mode.
    #[must_use]
    fn mul_in_timing(&self, other: &Self) -> Self;
    /// `square` for a caller that holds the timing mode.
    #[must_use]
    fn square_in_timing(&self) -> Self;
    // laws: unverified -- generic trait default method over uninstantiated Self
    /// Writes `left + right` into `output`, for a caller that holds the timing mode.
    fn add_into_in_timing(left: &Self, right: &Self, output: &mut Self) {
        *output = left.add_in_timing(right);
    }
    // laws: unverified -- generic trait default method over uninstantiated Self
    /// Writes `left - right` into `output`, for a caller that holds the timing mode.
    fn sub_into_in_timing(left: &Self, right: &Self, output: &mut Self) {
        *output = left.sub_in_timing(right);
    }
    // laws: unverified -- generic trait default method over uninstantiated Self
    /// Writes `left * right` into `output`, for a caller that holds the timing mode.
    fn mul_into_in_timing(left: &Self, right: &Self, output: &mut Self) {
        *output = left.mul_in_timing(right);
    }
    // laws: unverified -- generic trait default method over uninstantiated Self
    /// Writes `value^2` into `output`, for a caller that holds the timing mode.
    fn square_into_in_timing(value: &Self, output: &mut Self) {
        *output = value.square_in_timing();
    }
    /// Writes `3 * b * value` into `output`, for the curve constant `b`, for a caller that holds
    /// the timing mode.
    fn mul_by_3b_into_in_timing(value: &Self, output: &mut Self);
}

/// The zero test, selection and inversion of a secret element of a coordinate field, for a
/// caller that holds the timing mode.
pub trait SecretField: Sized {
    /// The scratch of a secret inversion.
    type SecretScratch: Zeroize + fmt::Debug;
    /// Inversion scratch of zeros.
    const SCRATCH_ZERO: Self::SecretScratch;
    /// Returns 1 when the element is zero and 0 otherwise, for a caller that holds the timing
    /// mode.
    #[must_use]
    fn zero_flag_in_timing(&self) -> u64;
    /// Returns `selected` when the low bit of `on` is 1, for a caller that holds the timing mode.
    #[must_use]
    fn select_in_timing(on: u64, selected: &Self, other: &Self) -> Self;
    // laws: unverified -- generic trait default method over uninstantiated Self
    /// Writes `selected` into `self` when `mask == u64::MAX` and keeps `self` when `mask == 0`,
    /// for a mask already produced behind a timing barrier.
    fn select_assign_mask_in_timing(&mut self, mask: u64, selected: &Self) {
        self.select_assign_in_timing(mask & 1, selected);
    }
    /// Writes `selected` into `out` when the low bit of `on` is 1 and keeps `out` when it is 0,
    /// for a caller that holds the timing mode.
    fn select_assign_in_timing(&mut self, on: u64, selected: &Self);
    /// Returns the inverse of a secret element without a chain buffer, for a caller that holds
    /// the timing mode.
    fn inverse_direct_in_timing(
        &self,
        scratch: &mut Self::SecretScratch,
    ) -> Result<Self, InverseError>;
    // laws: unverified -- generic trait default method over uninstantiated Self
    /// Writes the inverse of a secret element into `output`, for a caller that holds the timing
    /// mode.
    fn inverse_direct_into_in_timing(
        value: &Self,
        scratch: &mut Self::SecretScratch,
        output: &mut Self,
    ) -> Result<(), InverseError> {
        *output = value.inverse_direct_in_timing(scratch)?;
        Ok(())
    }
    // laws: unverified -- generic trait default method over uninstantiated Self
    /// Returns the inverse of a secret element, for a caller that holds the timing mode.
    fn inverse_in_timing(&self, scratch: &mut Self::SecretScratch) -> Result<Self, InverseError> {
        self.inverse_direct_in_timing(scratch)
    }
}

/// A point (X, Y, Z) that stands for (X / Z^2, Y / Z^3), or the point at infinity when Z is
/// zero.
#[derive(Debug, Clone, Copy)]
#[expect(clippy::min_ident_chars, reason = "x, y and z are the Jacobian coordinates X, Y and Z")]
pub struct Jacobian<F> {
    /// X.
    pub x: F,
    /// Y.
    pub y: F,
    /// Z.
    pub z: F,
}

/// A point in affine coordinates.
#[derive(Debug, Clone, Copy)]
#[expect(clippy::min_ident_chars, reason = "x and y are the affine coordinates")]
pub struct Affine<F> {
    /// x.
    pub x: F,
    /// y.
    pub y: F,
    /// Whether the point is the point at infinity, whose coordinates are zero.
    pub infinity: bool,
}

/// An affine entry of a precomputed comb table; the entry of index zero stands for infinity.
#[derive(Debug, Clone, Copy)]
#[expect(clippy::min_ident_chars, reason = "x and y are the affine coordinates")]
pub struct CombEntry<F> {
    /// x.
    pub x: F,
    /// y.
    pub y: F,
}

/// A canonical scalar of Fr as 32 little-endian bytes.
#[clippy::has_significant_drop]
pub struct CanonicalScalar {
    /// The bytes.
    bytes: [u8; field::FR_BYTES],
}

/// Borrowed immutable coordinates of a homogeneous projective point `(X : Y : Z)`.
#[expect(clippy::min_ident_chars, reason = "x, y and z are the homogeneous coordinates X, Y and Z")]
pub(crate) struct HomogeneousRef<'point, F> {
    /// X.
    x: &'point F,
    /// Y.
    y: &'point F,
    /// Z.
    z: &'point F,
}

/// Borrowed mutable coordinates of a homogeneous projective point `(X : Y : Z)`.
#[expect(clippy::min_ident_chars, reason = "x, y and z are the homogeneous coordinates X, Y and Z")]
pub(crate) struct HomogeneousMut<'point, F> {
    /// X.
    x: &'point mut F,
    /// Y.
    y: &'point mut F,
    /// Z.
    z: &'point mut F,
}

/// The scratch of the secret scalar multiplications and affine conversions.
#[clippy::has_significant_drop]
pub struct ScalarScratch<F: Coordinate> {
    /// The fifteen nonzero subset sums of the basis (`table[k - 1]` holds entry `k`), normalized
    /// to affine `(x, y)`.
    table: [CombEntry<F>; NONZERO_TABLE_LEN],
    /// The accumulator and the doubled point; during table construction and normalization, their
    /// coordinates hold six of the eleven temporary `Z` values of the sum slots.
    points: [Jacobian<F>; SCRATCH_POINTS],
    /// The selected affine entry; during table construction and normalization, its coordinates
    /// hold two of the eleven temporary `Z` values.
    selected: CombEntry<F>,
    /// The remaining three temporary `Z` values of the eleven sum slots.
    extra_z: [F; EXTRA_Z_SLOTS],
    /// The intermediate values.
    values: [F; INTERNAL_VALUES],
    /// The selection conditions.
    conditions: [u64; CONDITIONS],
    /// Bitmask of table entries equal to the point at infinity (bit 0 is always 1).
    infinity_mask: u64,
    /// The four base-x digits of the scalar, each below x.
    digits: [u64; BASIS_LEN],
    /// The quotient of the digit decomposition.
    quotient: [u64; field::FR_LIMBS],
    /// The scratch of the inversion.
    field: F::SecretScratch,
}

impl<F: Coordinate> Jacobian<F> {
    /// The point at infinity.
    pub const INFINITY: Self = Self { x: F::ZERO, y: F::ONE, z: F::ZERO };

    // laws: unverified -- generic Coordinate parameter outside concrete SMT subset
    /// Returns the point of an affine point.
    #[must_use]
    pub fn from_affine(point: &Affine<F>) -> Self {
        let finite = Self { x: point.x, y: point.y, z: F::ONE };
        Self::select(Choice::from_low_bit(u8::from(point.infinity)), &Self::INFINITY, &finite)
    }

    // laws: unverified -- generic Coordinate parameter outside concrete SMT subset
    /// Returns `selected` when `choice` is 1 and `other` when it is 0, with no branch.
    #[must_use]
    pub fn select(choice: Choice, selected: &Self, other: &Self) -> Self {
        Self {
            x: F::select(choice, &selected.x, &other.x),
            y: F::select(choice, &selected.y, &other.y),
            z: F::select(choice, &selected.z, &other.z),
        }
    }

    // laws: unverified -- generic Coordinate parameter under bittensor_timing timing barrier
    /// Writes `scalar * P` into `output`, for the basis P, -psi(P), psi^2(P), -psi^3(P) of a
    /// point P, by the four base-x digits of the scalar and a table of the subset sums of the
    /// basis.
    // reason: acts as a timing barrier so no secret arithmetic moves past restoring DIT.
    #[inline(never)]
    pub fn mul_scalar_projective_endomorphism_secret(
        basis: &[Self; BASIS_LEN],
        scalar: &CanonicalScalar,
        scratch: &mut ScalarScratch<F>,
        output: &mut Self,
    ) -> Result<(), InverseError> {
        let _timing_guard = DataIndependentTiming::enable();
        scratch.load_and_normalize_basis(basis)?;
        Self::mul_endomorphism_from_table_in_timing(scalar, scratch, output)
    }

    // laws: unverified -- generic Coordinate parameter under bittensor_timing timing barrier
    /// Writes `scalar * G` into `output`, for the point G whose comb table of the subset sums of
    /// G, 2^64 G, 2^128 G and 2^192 G is `table`.
    // reason: acts as a timing barrier so no secret arithmetic moves past restoring DIT.
    #[inline(never)]
    pub fn mul_scalar_projective_comb_secret(
        table: &[CombEntry<F>; TABLE_LEN],
        scalar: &CanonicalScalar,
        scratch: &mut ScalarScratch<F>,
        output: &mut Self,
    ) {
        let _timing_guard = DataIndependentTiming::enable();
        let [_, nonzero_table @ ..] = table;
        let ScalarScratch {
            table: _,
            points,
            selected,
            extra_z: _,
            values,
            conditions,
            infinity_mask: _,
            digits: _,
            quotient: _,
            field: _,
        } = scratch;
        let [accumulator, doubled] = points;
        let first_digit = scalar::comb_digit(&scalar.bytes, WINDOWS - 1);
        let _: u64 = select_table_entry(nonzero_table, 1, first_digit, selected);
        accumulator.x = selected.x;
        accumulator.y = selected.y;
        accumulator.z = F::ZERO;
        let one = F::ONE;
        accumulator.z.select_assign_in_timing(scalar::nonzero_small(first_digit), &one);
        if let Some((mixed_values, _)) = values.split_first_chunk_mut::<MIXED_ADD_VALUES>() {
            for window in (0..(WINDOWS - 1)).rev() {
                Self::double_homogeneous_secret(accumulator, mixed_values, doubled);
                let digit = scalar::comb_digit(&scalar.bytes, window);
                let addend_infinity = select_table_entry(nonzero_table, 1, digit, selected);
                Self::add_mixed_homogeneous_secret(
                    &HomogeneousRef::from_jacobian(doubled),
                    selected,
                    addend_infinity,
                    mixed_values,
                    &mut HomogeneousMut::from_jacobian(accumulator),
                );
            }
        }
        Self::homogeneous_to_jacobian_in_timing(accumulator, values, conditions, output);
    }

    // laws: unverified -- generic Coordinate parameter under bittensor_timing timing barrier
    /// Writes the affine points of two finite secret points into `output_first` and
    /// `output_second`, with one inversion of the product of their Z.
    // reason: acts as a timing barrier so no secret arithmetic moves past restoring DIT.
    #[inline(never)]
    pub fn to_affine_pair_secret(
        first: &Self,
        second: &Self,
        scratch: &mut ScalarScratch<F>,
        output_first: &mut Affine<F>,
        output_second: &mut Affine<F>,
    ) -> Result<(), InverseError> {
        let _timing_guard = DataIndependentTiming::enable();
        Self::to_affine_pair_in_timing(first, second, scratch, output_first, output_second)
    }

    // laws: unverified -- generic Coordinate parameter under bittensor_timing timing barrier
    /// Writes the affine point of a secret point into `output`.
    // reason: acts as a timing barrier so no secret arithmetic moves past restoring DIT.
    #[inline(never)]
    pub fn to_affine_secret(
        value: &Self,
        scratch: &mut ScalarScratch<F>,
        output: &mut Affine<F>,
    ) -> Result<(), InverseError> {
        let _timing_guard = DataIndependentTiming::enable();
        Self::to_affine_in_timing(value, scratch, output)
    }

    /// Writes `2 point` of a public point into `output`, by dbl-2009-l using four field
    /// temporaries.
    // reason: keeps 1 compiled copy of dbl-2009-l per coordinate field and keeps 4 field
    // temporaries out of callers' frames on Cortex-M33.
    #[inline(never)]
    pub(crate) fn double_into_in_timing(point: &Self, output: &mut Self) {
        let mut t0 = F::ZERO;
        let mut t1 = F::ZERO;
        let mut t2 = F::ZERO;
        let mut t3 = F::ZERO;
        F::square_into_in_timing(&point.x, &mut t0);
        F::square_into_in_timing(&point.y, &mut t1);
        F::square_into_in_timing(&t1, &mut t2);
        F::add_into_in_timing(&point.x, &t1, &mut t3);
        F::square_into_in_timing(&t3, &mut t1);
        F::sub_into_in_timing(&t1, &t0, &mut t3);
        F::sub_into_in_timing(&t3, &t2, &mut t1);
        F::add_into_in_timing(&t1, &t1, &mut t3);
        F::add_into_in_timing(&t0, &t0, &mut t1);
        F::add_into_in_timing(&t1, &t0, &mut output.y);
        F::square_into_in_timing(&output.y, &mut t0);
        F::add_into_in_timing(&t3, &t3, &mut t1);
        F::sub_into_in_timing(&t0, &t1, &mut output.x);
        F::sub_into_in_timing(&t3, &output.x, &mut t0);
        F::mul_into_in_timing(&output.y, &t0, &mut t1);
        F::add_into_in_timing(&t2, &t2, &mut t0);
        F::add_into_in_timing(&t0, &t0, &mut t2);
        F::add_into_in_timing(&t2, &t2, &mut t0);
        F::sub_into_in_timing(&t1, &t0, &mut output.y);
        F::mul_into_in_timing(&point.y, &point.z, &mut t0);
        F::add_into_in_timing(&t0, &t0, &mut output.z);
    }

    /// Writes `left + right` of public points into `output`, keeping doubling out of the addition
    /// stack frame so the two frames never nest on Cortex-M33.
    pub(crate) fn add_into_in_timing(left: &Self, right: &Self, output: &mut Self) {
        if Self::add_distinct_into_in_timing(left, right, output) {
            Self::double_into_in_timing(left, output);
        }
    }

    /// Writes `-x * point` of an affine point into `output`, converting to projective inside this
    /// frame so callers hold only `output`.
    // reason: keeps 1 projective copy of the affine input inside this frame instead of callers'
    // frames on Cortex-M33.
    #[inline(never)]
    pub(crate) fn mul_by_curve_parameter_affine_into(point: &Affine<F>, output: &mut Self) {
        let base = Self::from_affine(point);
        base.mul_by_curve_parameter_into(output);
    }

    /// [`Jacobian::mul_scalar_projective_endomorphism_secret`] when the caller holds the timing
    /// mode and has already placed the four affine basis points in `scratch.table[0, 1, 3, 7]`
    /// and their infinity bits in `scratch.infinity_mask`.
    pub(crate) fn mul_endomorphism_from_table_in_timing(
        scalar: &CanonicalScalar,
        scratch: &mut ScalarScratch<F>,
        output: &mut Self,
    ) -> Result<(), InverseError> {
        scratch.fill_table_from_basis();
        scratch.normalize_table()?;
        scalar::decompose(&scalar.bytes, scratch);
        let ScalarScratch {
            table,
            points,
            selected,
            extra_z: _,
            values,
            conditions,
            infinity_mask,
            digits,
            quotient: _,
            field: _,
        } = scratch;
        let [accumulator, doubled] = points;
        let first_digit = scalar::endomorphism_digit(digits, WINDOWS - 1);
        let first_infinity = select_table_entry(table, *infinity_mask, first_digit, selected);
        accumulator.x = selected.x;
        accumulator.y = selected.y;
        accumulator.z = F::ONE;
        let zero = F::ZERO;
        accumulator.z.select_assign_in_timing(first_infinity, &zero);
        if let Some((mixed_values, _)) = values.split_first_chunk_mut::<MIXED_ADD_VALUES>() {
            for window in (0..(WINDOWS - 1)).rev() {
                Self::double_homogeneous_secret(accumulator, mixed_values, doubled);
                let digit = scalar::endomorphism_digit(digits, window);
                let addend_infinity = select_table_entry(table, *infinity_mask, digit, selected);
                Self::add_mixed_homogeneous_secret(
                    &HomogeneousRef::from_jacobian(doubled),
                    selected,
                    addend_infinity,
                    mixed_values,
                    &mut HomogeneousMut::from_jacobian(accumulator),
                );
            }
        }
        Self::homogeneous_to_jacobian_in_timing(accumulator, values, conditions, output);
        Ok(())
    }

    /// Writes `point + addend` into `output` in homogeneous projective coordinates for an affine
    /// `addend` (infinite iff `addend_infinity & 1 == 1`), by the complete mixed addition
    /// madd-2015-rcb-a0 of Renes, Costello and Batina.
    // reason: compiles 1 copy of mixed addition as a barrier for unknown operands.
    #[inline(never)]
    pub(crate) fn add_mixed_homogeneous_secret(
        point: &HomogeneousRef<'_, F>,
        addend: &CombEntry<F>,
        addend_infinity: u64,
        values: &mut [F; MIXED_ADD_VALUES],
        output: &mut HomogeneousMut<'_, F>,
    ) {
        let [t0, t1, t2, t3, t4, t5, t6] = values;
        F::mul_into_in_timing(point.x, &addend.x, t0);
        F::mul_into_in_timing(point.y, &addend.y, t1);
        F::add_into_in_timing(&addend.x, &addend.y, t2);
        F::add_into_in_timing(point.x, point.y, t3);
        F::mul_into_in_timing(t2, t3, t4);
        F::add_into_in_timing(t0, t1, t5);
        F::sub_into_in_timing(t4, t5, t3);
        F::mul_into_in_timing(&addend.y, point.z, t2);
        F::add_into_in_timing(t2, point.y, t4);
        F::mul_into_in_timing(&addend.x, point.z, t2);
        F::add_into_in_timing(t2, point.x, t5);
        F::add_into_in_timing(t0, t0, t2);
        F::add_into_in_timing(t2, t0, t6);
        F::mul_by_3b_into_in_timing(point.z, t2);
        F::add_into_in_timing(t1, t2, output.z);
        F::sub_into_in_timing(t1, t2, t0);
        F::mul_by_3b_into_in_timing(t5, t2);
        F::mul_into_in_timing(t4, t2, t1);
        F::mul_into_in_timing(t3, t0, t5);
        F::sub_into_in_timing(t5, t1, output.x);
        F::mul_into_in_timing(t2, t6, t5);
        F::mul_into_in_timing(t0, output.z, t1);
        F::add_into_in_timing(t1, t5, output.y);
        F::mul_into_in_timing(t6, t3, t2);
        F::mul_into_in_timing(output.z, t4, t1);
        F::add_into_in_timing(t1, t2, output.z);
        output.select_assign_in_timing(addend_infinity, point);
    }

    // laws: unverified -- generic Coordinate parameter outside concrete SMT subset
    /// Returns whether the point is the point at infinity.
    #[must_use]
    pub fn is_infinity(&self) -> bool {
        self.z.is_zero()
    }

    // laws: unverified -- generic Coordinate parameter outside concrete SMT subset
    /// Returns whether two public points are the same point.
    #[must_use]
    pub fn eql(&self, other: &Self) -> bool {
        if self.is_infinity() {
            return other.is_infinity();
        }
        if other.is_infinity() {
            return false;
        }
        let _timing_guard = DataIndependentTiming::enable();
        let self_z2 = self.z.square_in_timing();
        let other_z2 = other.z.square_in_timing();
        if !self.x.mul_in_timing(&other_z2).eql(&other.x.mul_in_timing(&self_z2)) {
            return false;
        }
        self.y
            .mul_in_timing(&other.z)
            .mul_in_timing(&other_z2)
            .eql(&other.y.mul_in_timing(&self.z).mul_in_timing(&self_z2))
    }

    // laws: unverified -- generic Coordinate parameter outside concrete SMT subset
    /// Returns `-self`.
    #[must_use]
    pub fn neg(&self) -> Self {
        Self { x: self.x, y: self.y.neg(), z: self.z }
    }

    // laws: unverified -- generic Coordinate parameter outside concrete SMT subset
    /// Returns `2 self` of a public point, by the doubling dbl-2009-l of the Explicit-Formulas
    /// Database.
    #[must_use]
    pub fn double(&self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        let mut output = Self::INFINITY;
        Self::double_into_in_timing(self, &mut output);
        output
    }

    // laws: unverified -- generic Coordinate parameter outside concrete SMT subset
    /// Returns `self + other` of public points, for any two points, by the addition add-2007-bl of
    /// the Explicit-Formulas Database.
    #[must_use]
    pub fn add(&self, other: &Self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        let mut output = Self::INFINITY;
        Self::add_into_in_timing(self, other, &mut output);
        output
    }

    // laws: unverified -- generic Coordinate parameter outside concrete SMT subset
    /// Returns `scalar * self` of a public point and a public little-endian scalar, by doubling
    /// and adding from bit 255 down.
    #[must_use]
    pub fn mul_scalar(&self, scalar_le: &[u8; field::FR_BYTES]) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        let mut output = Self::INFINITY;
        let mut next = Self::INFINITY;
        for &byte in scalar_le.iter().rev() {
            for shift in (0..u8::BITS).rev() {
                Self::double_into_in_timing(&output, &mut next);
                output = next;
                if byte.wrapping_shr(shift) & 1 != 0 {
                    Self::add_into_in_timing(&output, self, &mut next);
                    output = next;
                }
            }
        }
        output
    }

    // laws: unverified -- generic Coordinate parameter outside concrete SMT subset
    /// Returns `-x * self` for the curve parameter x, so `x * self` for the BLS12-381 seed.
    #[must_use]
    pub fn mul_by_curve_parameter(&self) -> Self {
        let mut output = Self::INFINITY;
        self.mul_by_curve_parameter_into(&mut output);
        output
    }

    // laws: unverified -- generic Coordinate parameter outside concrete SMT subset
    /// Returns the affine point of a public point.
    #[must_use]
    pub fn affine(&self) -> Affine<F> {
        match self.z.inverse() {
            Ok(z_inverse) => {
                let z2 = z_inverse.square();
                Affine { x: self.x.mul(&z2), y: self.y.mul(&z2).mul(&z_inverse), infinity: false }
            }
            Err(InverseError::NotInvertible) => Affine { x: F::ZERO, y: F::ZERO, infinity: true },
        }
    }

    /// Returns whether `self` represents the same curve point as affine `other`.
    // reason: keeps 3 field temporaries out of subgroup-check caller frames on Cortex-M33.
    #[inline(never)]
    pub(crate) fn eql_affine(&self, other: &Affine<F>) -> bool {
        if self.is_infinity() || other.infinity {
            return self.is_infinity() == other.infinity;
        }
        let _timing_guard = DataIndependentTiming::enable();
        let mut z2 = F::ZERO;
        let mut expected = F::ZERO;
        F::square_into_in_timing(&self.z, &mut z2);
        F::mul_into_in_timing(&other.x, &z2, &mut expected);
        if !self.x.eql(&expected) {
            return false;
        }
        let mut z3 = F::ZERO;
        F::mul_into_in_timing(&self.z, &z2, &mut z3);
        F::mul_into_in_timing(&other.y, &z3, &mut expected);
        self.y.eql(&expected)
    }

    /// Writes `-x * self` into `output` for the curve parameter x, keeping only one intermediate
    /// projective point on the stack.
    // reason: keeps 1 intermediate projective point out of G2 subgroup checks and hash-to-G1
    // cofactor clearing frames on Cortex-M33.
    #[inline(never)]
    pub(crate) fn mul_by_curve_parameter_into(&self, output: &mut Self) {
        let _timing_guard = DataIndependentTiming::enable();
        *output = *self;
        let mut next = Self::INFINITY;
        for shift in (0..(u64::BITS - 1)).rev() {
            Self::double_into_in_timing(output, &mut next);
            *output = next;
            if field::CURVE_PARAMETER.wrapping_shr(shift) & 1 != 0 {
                Self::add_into_in_timing(output, self, &mut next);
                *output = next;
            }
        }
        output.y = output.y.neg();
    }

    /// Writes `left + right` of public points into `output` when `left != right`; returns `true`
    /// without writing `output` when `left == right` so the caller doubles after this frame pops.
    // reason: keeps 1 compiled copy of add-2007-bl per coordinate field and prevents nesting
    // double_into_in_timing's 800 B frame on top of add-2007-bl's 7 field temporaries.
    #[inline(never)]
    #[expect(clippy::min_ident_chars, reason = "h is the standard name in add-2007-bl")]
    fn add_distinct_into_in_timing(left: &Self, right: &Self, output: &mut Self) -> bool {
        if left.is_infinity() {
            *output = *right;
            return false;
        }
        if right.is_infinity() {
            *output = *left;
            return false;
        }
        let mut z1z1 = F::ZERO;
        let mut z2z2 = F::ZERO;
        let mut u1 = F::ZERO;
        let mut s1 = F::ZERO;
        let mut h = F::ZERO;
        let mut t0 = F::ZERO;
        let mut t1 = F::ZERO;
        F::square_into_in_timing(&left.z, &mut z1z1);
        F::square_into_in_timing(&right.z, &mut z2z2);
        F::mul_into_in_timing(&left.x, &z2z2, &mut u1);
        F::mul_into_in_timing(&right.x, &z1z1, &mut t0);
        F::sub_into_in_timing(&t0, &u1, &mut h);
        F::mul_into_in_timing(&left.y, &right.z, &mut t0);
        F::mul_into_in_timing(&t0, &z2z2, &mut s1);
        F::mul_into_in_timing(&right.y, &left.z, &mut t0);
        F::mul_into_in_timing(&t0, &z1z1, &mut t1);
        F::sub_into_in_timing(&t1, &s1, &mut t0);
        if h.is_zero() {
            if t0.is_zero() {
                return true;
            }
            *output = Self::INFINITY;
            return false;
        }
        F::add_into_in_timing(&t0, &t0, &mut t1);
        F::add_into_in_timing(&h, &h, &mut t0);
        F::square_into_in_timing(&t0, &mut output.z);
        F::mul_into_in_timing(&h, &output.z, &mut t0);
        F::mul_into_in_timing(&u1, &output.z, &mut output.y);
        F::square_into_in_timing(&t1, &mut output.z);
        F::sub_into_in_timing(&output.z, &t0, &mut u1);
        F::add_into_in_timing(&output.y, &output.y, &mut output.z);
        F::sub_into_in_timing(&u1, &output.z, &mut output.x);
        F::sub_into_in_timing(&output.y, &output.x, &mut u1);
        F::mul_into_in_timing(&t1, &u1, &mut output.z);
        F::mul_into_in_timing(&s1, &t0, &mut t1);
        F::add_into_in_timing(&t1, &t1, &mut t0);
        F::sub_into_in_timing(&output.z, &t0, &mut output.y);
        F::add_into_in_timing(&left.z, &right.z, &mut t0);
        F::square_into_in_timing(&t0, &mut t1);
        F::sub_into_in_timing(&t1, &z1z1, &mut t0);
        F::sub_into_in_timing(&t0, &z2z2, &mut t1);
        F::mul_into_in_timing(&t1, &h, &mut output.z);
        false
    }

    /// Converts a homogeneous projective point `(X : Y : Z)` standing for `(X/Z, Y/Z)` into
    /// Jacobian coordinates `(X*Z, Y*Z^2, Z)`, or `INFINITY` when `Z == 0`.
    fn homogeneous_to_jacobian_in_timing(
        point: &Self,
        values: &mut [F; INTERNAL_VALUES],
        conditions: &mut [u64; CONDITIONS],
        output: &mut Self,
    ) {
        let [z2, one, ..] = values;
        let [infinity, ..] = conditions;
        *infinity = point.z.zero_flag_in_timing();
        F::mul_into_in_timing(&point.x, &point.z, &mut output.x);
        F::square_into_in_timing(&point.z, z2);
        F::mul_into_in_timing(&point.y, z2, &mut output.y);
        *one = F::ONE;
        output.y.select_assign_in_timing(*infinity, one);
        output.z = point.z;
    }

    /// [`Jacobian::to_affine_pair_secret`] for a caller that holds the timing mode.
    fn to_affine_pair_in_timing(
        first: &Self,
        second: &Self,
        scratch: &mut ScalarScratch<F>,
        output_first: &mut Affine<F>,
        output_second: &mut Affine<F>,
    ) -> Result<(), InverseError> {
        let [v0, v1, v2, v3, v4, v5, ..] = &mut scratch.values;
        F::mul_into_in_timing(&first.z, &second.z, v0);
        F::inverse_direct_into_in_timing(v0, &mut scratch.field, v1)?;
        F::mul_into_in_timing(v1, &second.z, v2);
        F::mul_into_in_timing(v1, &first.z, v3);
        F::square_into_in_timing(v2, v4);
        F::mul_into_in_timing(&first.x, v4, &mut output_first.x);
        F::mul_into_in_timing(&first.y, v4, v5);
        F::mul_into_in_timing(v5, v2, &mut output_first.y);
        output_first.infinity = false;
        F::square_into_in_timing(v3, v4);
        F::mul_into_in_timing(&second.x, v4, &mut output_second.x);
        F::mul_into_in_timing(&second.y, v4, v5);
        F::mul_into_in_timing(v5, v3, &mut output_second.y);
        output_second.infinity = false;
        Ok(())
    }

    /// [`Jacobian::to_affine_secret`] for a caller that holds the timing mode.
    fn to_affine_in_timing(
        value: &Self,
        scratch: &mut ScalarScratch<F>,
        output: &mut Affine<F>,
    ) -> Result<(), InverseError> {
        let [infinity_flag, ..] = &mut scratch.conditions;
        *infinity_flag = value.z.zero_flag_in_timing();
        let infinity = *infinity_flag;
        let [v0, v1, v2, v3, v4, v5, ..] = &mut scratch.values;
        *v0 = F::ONE;
        *v1 = value.z;
        v1.select_assign_in_timing(infinity, v0);
        F::inverse_direct_into_in_timing(v1, &mut scratch.field, v2)?;
        F::square_into_in_timing(v2, v3);
        F::mul_into_in_timing(&value.x, v3, &mut output.x);
        F::mul_into_in_timing(&value.y, v3, v4);
        F::mul_into_in_timing(v4, v2, &mut output.y);
        *v5 = F::ZERO;
        output.x.select_assign_in_timing(infinity, v5);
        output.y.select_assign_in_timing(infinity, v5);
        output.infinity = secret_bool(infinity);
        Ok(())
    }

    /// Writes `2 value` into `output` in homogeneous projective coordinates, by the complete
    /// formula dbl-2015-rcb-a0 of Renes, Costello and Batina.
    // reason: compiles 1 copy of doubling as a barrier for unknown operands.
    #[inline(never)]
    fn double_homogeneous_secret(
        value: &Self,
        values: &mut [F; MIXED_ADD_VALUES],
        output: &mut Self,
    ) {
        let [t0, t1, t2, t3, ..] = values;
        F::square_into_in_timing(&value.y, t0);
        F::add_into_in_timing(t0, t0, t1);
        F::add_into_in_timing(t1, t1, t2);
        F::add_into_in_timing(t2, t2, t3);
        F::mul_into_in_timing(&value.y, &value.z, t1);
        F::mul_into_in_timing(t1, t3, &mut output.z);
        F::square_into_in_timing(&value.z, t1);
        F::mul_by_3b_into_in_timing(t1, t2);
        F::mul_into_in_timing(t2, t3, &mut output.x);
        F::add_into_in_timing(t0, t2, t3);
        F::add_into_in_timing(t2, t2, t1);
        F::add_into_in_timing(t1, t2, &mut output.y);
        F::sub_into_in_timing(t0, &output.y, t1);
        F::mul_into_in_timing(t1, t3, t2);
        F::add_into_in_timing(&output.x, t2, &mut output.y);
        F::mul_into_in_timing(&value.x, &value.y, t2);
        F::mul_into_in_timing(t1, t2, t3);
        F::add_into_in_timing(t3, t3, &mut output.x);
    }
}

impl<'point, F> HomogeneousRef<'point, F> {
    /// Borrows an affine entry paired with its homogeneous `Z`.
    pub(crate) const fn from_parts(entry: &'point CombEntry<F>, z_coord: &'point F) -> Self {
        Self { x: &entry.x, y: &entry.y, z: z_coord }
    }

    /// Borrows the coordinates of a `Jacobian` point.
    const fn from_jacobian(point: &'point Jacobian<F>) -> Self {
        Self { x: &point.x, y: &point.y, z: &point.z }
    }
}

impl<'point, F> HomogeneousMut<'point, F> {
    /// Mutably borrows an affine entry paired with its homogeneous `Z`.
    pub(crate) const fn from_parts(
        entry: &'point mut CombEntry<F>,
        z_coord: &'point mut F,
    ) -> Self {
        Self { x: &mut entry.x, y: &mut entry.y, z: z_coord }
    }

    /// Mutably borrows the coordinates of a `Jacobian` point.
    const fn from_jacobian(point: &'point mut Jacobian<F>) -> Self {
        Self { x: &mut point.x, y: &mut point.y, z: &mut point.z }
    }
}

impl<F: Coordinate> HomogeneousMut<'_, F> {
    /// Writes `selected` into `self` when the low bit of `on` is 1 and keeps `self` when it is 0,
    /// with one timing barrier across all three coordinates.
    fn select_assign_in_timing(&mut self, on: u64, selected: &HomogeneousRef<'_, F>) {
        let mask = montgomery::select_mask(on);
        self.x.select_assign_mask_in_timing(mask, selected.x);
        self.y.select_assign_mask_in_timing(mask, selected.y);
        self.z.select_assign_mask_in_timing(mask, selected.z);
    }
}

impl<F: Coordinate> CombEntry<F> {
    /// Writes `selected` into `self` when the low bit of `on` is 1 and keeps `self` when it is 0,
    /// with one timing barrier across both coordinates.
    // reason: acts as a barrier so that the selection is compiled once for unknown operands.
    #[inline(never)]
    pub(crate) fn select_assign_in_timing(&mut self, on: u64, selected: &Self) {
        let mask = montgomery::select_mask(on);
        self.x.select_assign_mask_in_timing(mask, &selected.x);
        self.y.select_assign_mask_in_timing(mask, &selected.y);
    }
}

/// Scans the fifteen nonzero entries of `table` in constant time into `selected`, returning 1 when
/// `digit == 0` or the matched entry is marked infinite in `infinity_mask`.
fn select_table_entry<F: Coordinate>(
    table: &[CombEntry<F>; NONZERO_TABLE_LEN],
    infinity_mask: u64,
    digit: u64,
    selected: &mut CombEntry<F>,
) -> u64 {
    *selected = CombEntry { x: F::ZERO, y: F::ONE };
    let mut selected_infinity = scalar::equal_small(digit, 0);
    let mut index: u32 = 1;
    for entry in table {
        let matched = scalar::equal_small(digit, u64::from(index));
        selected.select_assign_in_timing(matched, entry);
        // reason: `index` runs from 1 to 15, well below `u64::BITS`.
        selected_infinity |= matched & (infinity_mask.wrapping_shr(index) & 1);
        // reason: `index` runs from 1 to 15.
        index = index.wrapping_add(1);
    }
    selected_infinity
}

impl<F: Coordinate> Zeroize for Jacobian<F> {
    // laws: unverified -- generic Coordinate parameter wipes via foreign zeroize crate
    fn zeroize(&mut self) {
        self.x.zeroize();
        self.y.zeroize();
        self.z.zeroize();
    }
}

impl<F: Coordinate> Affine<F> {
    // laws: unverified -- generic Coordinate parameter outside concrete SMT subset
    /// Returns `selected` when `choice` is 1 and `other` when it is 0, with no branch.
    #[must_use]
    pub fn select(choice: Choice, selected: &Self, other: &Self) -> Self {
        Self {
            x: F::select(choice, &selected.x, &other.x),
            y: F::select(choice, &selected.y, &other.y),
            infinity: bittensor_timing::select(
                u8::from(selected.infinity),
                u8::from(other.infinity),
                choice,
            ) != 0,
        }
    }

    // laws: unverified -- generic Coordinate parameter outside concrete SMT subset
    /// Returns whether two points have the same coordinates and infinity flag, after comparing
    /// all three.
    #[must_use]
    pub fn eql(&self, other: &Self) -> bool {
        let infinity_equal = self.infinity == other.infinity;
        let x_equal = self.x.eql(&other.x);
        let y_equal = self.y.eql(&other.y);
        infinity_equal & x_equal & y_equal
    }
}

impl<F: Coordinate> Zeroize for Affine<F> {
    // laws: unverified -- generic Coordinate parameter wipes via foreign zeroize crate
    fn zeroize(&mut self) {
        self.x.zeroize();
        self.y.zeroize();
        self.infinity.zeroize();
    }
}

impl CanonicalScalar {
    /// The scalar zero.
    pub const ZERO: Self = Self { bytes: [0; field::FR_BYTES] };

    /// Exposes the secret little-endian bytes.
    #[must_use]
    pub const fn expose_secret(&self) -> &[u8; field::FR_BYTES] {
        &self.bytes
    }

    // laws: unverified -- encodes Fr scalar under bittensor_timing data-independent timing barrier
    /// Writes the canonical encoding of `scalar` into the scalar.
    pub fn encode_from(&mut self, scalar: &Fr) {
        self.bytes = scalar.encode();
    }

    /// Exposes the secret little-endian bytes for a reduction that writes a canonical scalar in
    /// place.
    pub(crate) const fn expose_secret_mut(&mut self) -> &mut [u8; field::FR_BYTES] {
        &mut self.bytes
    }
}

impl Zeroize for CanonicalScalar {
    // laws: unverified -- wipes canonical scalar bytes through foreign zeroize crate
    fn zeroize(&mut self) {
        wipe::bytes(&mut self.bytes);
    }
}

impl Drop for CanonicalScalar {
    // laws: unverified -- wipes canonical scalar bytes on drop via zeroize
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl ZeroizeOnDrop for CanonicalScalar {}

impl fmt::Debug for CanonicalScalar {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CanonicalScalar(<redacted>)")
    }
}

impl<F: Coordinate> Drop for ScalarScratch<F> {
    // laws: unverified -- wipes generic scalar scratch state on drop via zeroize
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl<F: Coordinate> ZeroizeOnDrop for ScalarScratch<F> {}

impl<F: Coordinate> fmt::Debug for ScalarScratch<F> {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScalarScratch(<redacted>)")
    }
}

/// Returns whether `bit` is nonzero.
// reason: acts as a barrier so the flag is read as an unknown operand.
#[inline(never)]
fn secret_bool(bit: u64) -> bool {
    bittensor_timing::opaque_u64(bit) != 0
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::format;
    use core::mem;

    use super::*;

    #[test]
    fn canonical_scalar_wipes_on_zeroize_and_has_drop() {
        assert!(mem::needs_drop::<CanonicalScalar>());
        let mut scalar = CanonicalScalar::ZERO;
        scalar.encode_from(&Fr::ONE);
        assert_ne!(scalar.expose_secret(), &[0; field::FR_BYTES]);
        scalar.zeroize();
        assert_eq!(scalar.expose_secret(), &[0; field::FR_BYTES]);
        assert_eq!(format!("{scalar:?}"), "CanonicalScalar(<redacted>)");
    }

    #[test]
    fn scalar_scratch_debug_output_is_redacted() {
        assert_eq!(format!("{:?}", ScalarScratch::<field::Fp>::ZERO), "ScalarScratch(<redacted>)");
    }
}
