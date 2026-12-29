//! The quadratic extension Fp2 = Fp\[u\] / (u^2 + 1) of the BLS12-381 base field.

use core::fmt;

use bittensor_timing::{Choice, DataIndependentTiming};
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

use crate::bls12_381::field::product::FpDouble;
use crate::bls12_381::field::{self, Fp, InverseError, SqrtError, montgomery};
use crate::bls12_381::jacobian::{
    Arithmetic, Coordinate, PublicField, SecretField, TimingArithmetic,
};

/// Elements of Fp in the scratch of a secret inversion.
const INVERSE_VALUES: usize = 2;

/// An element c0 + c1 u of Fp2.
#[derive(Debug, Clone, Copy)]
pub struct Fp2 {
    /// The real part.
    pub c0: Fp,
    /// The imaginary part.
    pub c1: Fp,
}

/// Unreduced double-width Fp2 accumulator (`c0, c1 in [0, p * 2^384)`), for lazy Karatsuba
/// reduction in `Fp2`, `Fp6`, and `Fp12`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Fp2Double {
    /// Real part accumulator.
    c0: FpDouble,
    /// Imaginary part accumulator.
    c1: FpDouble,
}

impl Fp2Double {
    /// Zero accumulator.
    pub(crate) const ZERO: Self = Self { c0: FpDouble::ZERO, c1: FpDouble::ZERO };

    /// Writes the unreduced Karatsuba product `left * right` into `output` (3 `Fp` muls, 0 reds),
    /// using only one temporary `FpDouble` on the stack.
    pub(crate) fn mul_into(left: &Fp2, right: &Fp2, output: &mut Self) {
        let mut v1 = FpDouble::ZERO;
        FpDouble::mul_into(&left.c0, &right.c0, &mut output.c0);
        FpDouble::mul_into(&left.c1, &right.c1, &mut v1);
        let left_sum =
            montgomery::add_unreduced_fp(left.c0.montgomery_limbs(), left.c1.montgomery_limbs());
        let right_sum =
            montgomery::add_unreduced_fp(right.c0.montgomery_limbs(), right.c1.montgomery_limbs());
        FpDouble::mul_raw_into(&left_sum, &right_sum, &mut output.c1);
        output.c1.sub_raw_assign(&output.c0);
        output.c1.sub_raw_assign(&v1);
        output.c0.sub_mod_assign(&v1);
    }

    /// Reduces both coordinates into canonical [`Fp2`] via two Montgomery reductions.
    pub(crate) fn reduce_into(&self, output: &mut Fp2) {
        output.c0 = self.c0.reduce();
        output.c1 = self.c1.reduce();
    }

    /// Adds `other` into `self` modulo `p * 2^384`.
    pub(crate) fn add_assign(&mut self, other: &Self) {
        self.c0.add_mod_assign(&other.c0);
        self.c1.add_mod_assign(&other.c1);
    }

    /// Subtracts `other` from `self` modulo `p * 2^384`.
    pub(crate) fn sub_assign(&mut self, other: &Self) {
        self.c0.sub_mod_assign(&other.c0);
        self.c1.sub_mod_assign(&other.c1);
    }

    /// Multiplies `self` in place by `u + 1` modulo `p * 2^384`.
    pub(crate) fn mul_by_nonresidue_assign(&mut self) {
        let real = self.c0;
        self.c0.sub_mod_assign(&self.c1);
        self.c1.add_mod_assign(&real);
    }
}

/// The scratch of a secret inversion in Fp2.
#[clippy::has_significant_drop]
pub struct SecretScratch {
    /// The intermediate values.
    values: [Fp; INVERSE_VALUES],
    /// The scratch of the inversion in Fp.
    field: field::SecretScratch,
}

impl Fp2 {
    /// The multiplicative identity.
    pub const ONE: Self = Self { c0: Fp::ONE, c1: Fp::ZERO };
    /// The additive identity.
    pub const ZERO: Self = Self { c0: Fp::ZERO, c1: Fp::ZERO };

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Writes the inverse of a secret element into `output`.
    // reason: acts as a timing barrier so no secret arithmetic moves past restoring DIT.
    #[inline(never)]
    pub fn inverse_secret_into(
        value: &Self,
        scratch: &mut SecretScratch,
        output: &mut Self,
    ) -> Result<(), InverseError> {
        let _timing_guard = DataIndependentTiming::enable();
        Self::inverse_into_in_timing(value, scratch, output)
    }

    /// Writes `-value` into `output`, for a caller that holds the timing mode.
    pub(crate) fn neg_into_in_timing(value: &Self, output: &mut Self) {
        output.c0 = value.c0.neg_in_timing();
        output.c1 = value.c1.neg_in_timing();
    }

    /// Writes `value / 2` into `output` in constant time, for a caller that holds the timing mode.
    pub(crate) fn div2_into_in_timing(value: &Self, output: &mut Self) {
        output.c0 = value.c0.div2_in_timing();
        output.c1 = value.c1.div2_in_timing();
    }

    /// Writes `value * scalar` into `output` for an element `scalar` of Fp, for a caller holding
    /// DIT.
    pub(crate) fn mul_by_fp_into_in_timing(value: &Self, scalar: &Fp, output: &mut Self) {
        output.c0 = value.c0.mul_in_timing(scalar);
        output.c1 = value.c1.mul_in_timing(scalar);
    }

    /// Writes `value * (u + 1)` into `output`, for a caller that holds the timing mode.
    pub(crate) fn mul_by_nonresidue_into_in_timing(value: &Self, output: &mut Self) {
        let c0 = value.c0.sub_in_timing(&value.c1);
        let c1 = value.c0.add_in_timing(&value.c1);
        output.c0 = c0;
        output.c1 = c1;
    }

    /// Writes the conjugate c0 - c1 u of `value` into `output`, for a caller that holds DIT.
    pub(crate) fn conjugate_into_in_timing(value: &Self, output: &mut Self) {
        output.c0 = value.c0;
        output.c1 = value.c1.neg_in_timing();
    }

    /// [`Fp2::inverse_secret_into`] for a caller that holds the timing mode.
    pub(crate) fn inverse_into_in_timing(
        value: &Self,
        scratch: &mut SecretScratch,
        output: &mut Self,
    ) -> Result<(), InverseError> {
        let [t0, t1] = &mut scratch.values;
        *t0 = value.c0.square_in_timing();
        *t1 = value.c1.square_in_timing();
        *t0 = t0.add_in_timing(t1);
        *t1 = t0.inverse_direct_in_timing(&mut scratch.field)?;
        output.c0 = value.c0.mul_in_timing(t1);
        *t0 = value.c1.neg_in_timing();
        output.c1 = t0.mul_in_timing(t1);
        Ok(())
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns 1 when the element is zero and 0 otherwise, without a branch.
    // reason: acts as a timing barrier so no secret arithmetic moves past restoring DIT.
    #[inline(never)]
    #[must_use]
    pub fn zero_flag(&self) -> u64 {
        let _timing_guard = DataIndependentTiming::enable();
        self.zero_flag_in_timing()
    }

    /// [`Fp2::neg`] for a caller that holds the timing mode.
    pub(crate) fn neg_in_timing(&self) -> Self {
        Self { c0: self.c0.neg_in_timing(), c1: self.c1.neg_in_timing() }
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns the conjugate c0 - c1 u.
    // reason: acts as a timing barrier so no secret arithmetic moves past restoring DIT.
    #[inline(never)]
    #[must_use]
    pub fn conjugate(&self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        self.conjugate_in_timing()
    }

    /// [`Fp2::conjugate`] for a caller that holds the timing mode.
    pub(crate) fn conjugate_in_timing(&self) -> Self {
        Self { c0: self.c0, c1: self.c1.neg_in_timing() }
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns `self * scalar` for an element `scalar` of Fp.
    // reason: acts as a timing barrier so no secret arithmetic moves past restoring DIT.
    #[inline(never)]
    #[must_use]
    pub fn mul_by_fp(&self, scalar: &Fp) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        self.mul_by_fp_in_timing(scalar)
    }

    /// [`Fp2::mul_by_fp`] for a caller that holds the timing mode.
    pub(crate) fn mul_by_fp_in_timing(&self, scalar: &Fp) -> Self {
        Self { c0: self.c0.mul_in_timing(scalar), c1: self.c1.mul_in_timing(scalar) }
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns `self * (u + 1)`, the nonresidue of the sextic extension.
    // reason: acts as a timing barrier so no secret arithmetic moves past restoring DIT.
    #[inline(never)]
    #[must_use]
    pub fn mul_by_nonresidue(&self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        self.mul_by_nonresidue_in_timing()
    }

    /// [`Fp2::mul_by_nonresidue`] for a caller that holds the timing mode.
    pub(crate) fn mul_by_nonresidue_in_timing(&self) -> Self {
        Self { c0: self.c0.sub_in_timing(&self.c1), c1: self.c0.add_in_timing(&self.c1) }
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns a square root of the element in two `Fp` exponentiations and zero inversions.
    pub fn sqrt(&self) -> Result<Self, SqrtError> {
        let _timing_guard = DataIndependentTiming::enable();
        if self.zero_flag_in_timing() != 0 {
            return Ok(Self::ZERO);
        }
        let norm = self.c0.square_in_timing().add_in_timing(&self.c1.square_in_timing());
        let alpha = norm.mul_in_timing(&norm.pow_pm3_div4_in_timing());
        if !alpha.square_in_timing().eql(&norm) {
            return Err(SqrtError::NoSquareRoot);
        }
        let mut delta = self.c0.add_in_timing(&alpha).div2_in_timing();
        if delta.zero_flag_in_timing() != 0 {
            delta = self.c0.sub_in_timing(&alpha).div2_in_timing();
        }
        let inv_root = delta.pow_pm3_div4_in_timing();
        let root = delta.mul_in_timing(&inv_root);
        let imag = self.c1.div2_in_timing().mul_in_timing(&inv_root);
        if root.square_in_timing().eql(&delta) {
            Ok(Self { c0: root, c1: imag })
        } else {
            Ok(Self { c0: imag, c1: root.neg_in_timing() })
        }
    }

    // laws: unverified -- converts Montgomery Fp2 coordinates via multi-limb product loop
    /// Returns the sign arkworks writes in a compressed G2 point: whether c1 is above (p - 1) / 2,
    /// or c1 is zero and c0 is.
    #[must_use]
    pub fn ark_sort(&self) -> bool {
        self.c1.ark_sort() | (self.c1.eql(&Fp::ZERO) & self.c0.ark_sort())
    }

    /// Adds `other` into `self` in place, for a caller that holds the timing mode.
    pub(crate) fn add_assign_in_timing(&mut self, other: &Self) {
        self.c0 = self.c0.add_in_timing(&other.c0);
        self.c1 = self.c1.add_in_timing(&other.c1);
    }
}

impl Coordinate for Fp2 {}

impl Arithmetic for Fp2 {
    const ZERO: Self = Self::ZERO;

    const ONE: Self = Self::ONE;

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns `self + other`.
    // reason: acts as a timing barrier so no secret arithmetic moves past restoring DIT.
    #[inline(never)]
    fn add(&self, other: &Self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        self.add_in_timing(other)
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns `self - other`.
    // reason: acts as a timing barrier so no secret arithmetic moves past restoring DIT.
    #[inline(never)]
    fn sub(&self, other: &Self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        self.sub_in_timing(other)
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns `-self`.
    // reason: acts as a timing barrier so no secret arithmetic moves past restoring DIT.
    #[inline(never)]
    fn neg(&self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        self.neg_in_timing()
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns `self * other`.
    // reason: acts as a timing barrier so no secret arithmetic moves past restoring DIT.
    #[inline(never)]
    fn mul(&self, other: &Self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        self.mul_in_timing(other)
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns `self^2`.
    // reason: acts as a timing barrier so no secret arithmetic moves past restoring DIT.
    #[inline(never)]
    fn square(&self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        self.square_in_timing()
    }
}

impl PublicField for Fp2 {
    // laws: unverified -- compares multi-limb Montgomery coordinates via slice iterators
    /// Returns whether two elements are equal, after reading every limb of both.
    fn eql(&self, other: &Self) -> bool {
        self.c0.eql(&other.c0) & self.c1.eql(&other.c1)
    }

    // laws: unverified -- delegates to bittensor_timing data-independent timing barrier
    /// Returns whether the element is zero.
    fn is_zero(&self) -> bool {
        self.zero_flag() != 0
    }

    // laws: unverified -- runs Fp norm inversion under timing barrier
    /// Returns the inverse of a public element.
    fn inverse(&self) -> Result<Self, InverseError> {
        let norm_inverse = self.c0.square().add(&self.c1.square()).inverse()?;
        Ok(Self { c0: self.c0.mul(&norm_inverse), c1: self.c1.neg().mul(&norm_inverse) })
    }

    // laws: unverified -- selects coordinates using foreign bittensor_timing Choice
    /// Returns `selected` when `choice` is 1 and `other` when it is 0, with no branch.
    fn select(choice: Choice, selected: &Self, other: &Self) -> Self {
        Self {
            c0: Fp::select(choice, &selected.c0, &other.c0),
            c1: Fp::select(choice, &selected.c1, &other.c1),
        }
    }
}

impl TimingArithmetic for Fp2 {
    // laws: unverified -- adds multi-limb Montgomery coordinates via slice iterators
    /// [`Fp2::add`] for a caller that holds the timing mode.
    fn add_in_timing(&self, other: &Self) -> Self {
        Self { c0: self.c0.add_in_timing(&other.c0), c1: self.c1.add_in_timing(&other.c1) }
    }

    // laws: unverified -- subtracts multi-limb Montgomery coordinates via slice iterators
    /// [`Fp2::sub`] for a caller that holds the timing mode.
    fn sub_in_timing(&self, other: &Self) -> Self {
        Self { c0: self.c0.sub_in_timing(&other.c0), c1: self.c1.sub_in_timing(&other.c1) }
    }

    // laws: unverified -- runs Karatsuba lazy-reduction Fp2 multiplication exceeding SMT bound
    /// [`Fp2::mul`] for a caller that holds the timing mode, via Karatsuba lazy reduction
    /// (3 `Fp` muls + 2 reductions).
    fn mul_in_timing(&self, other: &Self) -> Self {
        let mut output = Self::ZERO;
        Self::mul_into_in_timing(self, other, &mut output);
        output
    }

    // laws: unverified -- squares Fp2 coordinates via multi-limb Montgomery arithmetic
    /// [`Fp2::square`] for a caller that holds the timing mode (2 `Fp` muls).
    fn square_in_timing(&self) -> Self {
        let sum = self.c0.add_in_timing(&self.c1);
        let diff = self.c0.sub_in_timing(&self.c1);
        let cross = self.c0.mul_in_timing(&self.c1);
        Self { c0: sum.mul_in_timing(&diff), c1: cross.add_in_timing(&cross) }
    }

    // laws: unverified -- adds multi-limb Montgomery coordinates via slice iterators
    /// Writes `left + right` into `output`, for a caller that holds the timing mode.
    fn add_into_in_timing(left: &Self, right: &Self, output: &mut Self) {
        output.c0 = left.c0.add_in_timing(&right.c0);
        output.c1 = left.c1.add_in_timing(&right.c1);
    }

    // laws: unverified -- subtracts multi-limb Montgomery coordinates via slice iterators
    /// Writes `left - right` into `output`, for a caller that holds the timing mode.
    fn sub_into_in_timing(left: &Self, right: &Self, output: &mut Self) {
        output.c0 = left.c0.sub_in_timing(&right.c0);
        output.c1 = left.c1.sub_in_timing(&right.c1);
    }

    // laws: unverified -- runs Karatsuba lazy-reduction Fp2 multiplication exceeding SMT bound
    /// Writes `left * right` into `output`, for a caller that holds the timing mode.
    fn mul_into_in_timing(left: &Self, right: &Self, output: &mut Self) {
        let mut wide = Fp2Double::ZERO;
        Fp2Double::mul_into(left, right, &mut wide);
        wide.reduce_into(output);
    }

    // laws: unverified -- squares Fp2 coordinates via multi-limb Montgomery arithmetic
    /// Writes `value^2` into `output`, for a caller that holds the timing mode.
    fn square_into_in_timing(value: &Self, output: &mut Self) {
        *output = value.square_in_timing();
    }

    // laws: unverified -- scales Fp2 coordinates via multi-limb Montgomery arithmetic
    /// Writes `12 * (u + 1) * value` (`3 * b` for G2 where `b = 4*(u + 1)`) into `output`,
    /// for a caller that holds the timing mode.
    fn mul_by_3b_into_in_timing(value: &Self, output: &mut Self) {
        let nr = value.mul_by_nonresidue_in_timing();
        let doubled = nr.add_in_timing(&nr);
        let four = doubled.add_in_timing(&doubled);
        let eight = four.add_in_timing(&four);
        Self::add_into_in_timing(&eight, &four, output);
    }
}

impl SecretField for Fp2 {
    type SecretScratch = SecretScratch;

    const SCRATCH_ZERO: SecretScratch = SecretScratch::ZERO;

    // laws: unverified -- scans Fp2 limbs via slice iterators and Zeroizing
    /// [`Fp2::zero_flag`] for a caller that holds the timing mode.
    fn zero_flag_in_timing(&self) -> u64 {
        let flags = Zeroizing::new([self.c0.zero_flag_in_timing(), self.c1.zero_flag_in_timing()]);
        let [real, imaginary] = &*flags;
        real & imaginary
    }

    // laws: unverified -- selects coordinates using foreign bittensor_timing Choice
    /// Returns `selected` when the low bit of `on` is 1 and `other` when it is 0, for a caller
    /// that holds the timing mode.
    fn select_in_timing(on: u64, selected: &Self, other: &Self) -> Self {
        Self {
            c0: Fp::select_in_timing(on, &selected.c0, &other.c0),
            c1: Fp::select_in_timing(on, &selected.c1, &other.c1),
        }
    }

    // laws: unverified -- masks Fp2 limbs via mutable slice iterators
    /// [`SecretField::select_assign_mask_in_timing`] by coordinate.
    fn select_assign_mask_in_timing(&mut self, mask: u64, selected: &Self) {
        self.c0.select_assign_mask_in_timing(mask, &selected.c0);
        self.c1.select_assign_mask_in_timing(mask, &selected.c1);
    }

    // laws: unverified -- builds mask behind foreign bittensor_timing opaque barrier
    /// [`SecretField::select_assign_in_timing`] with one timing barrier for both coordinates.
    fn select_assign_in_timing(&mut self, on: u64, selected: &Self) {
        self.select_assign_mask_in_timing(montgomery::select_mask(on), selected);
    }

    // laws: unverified -- runs Fp2 norm safegcd inversion over multi-limb arrays
    /// Returns the inverse of a secret element, for a caller that holds the timing mode.
    fn inverse_direct_in_timing(&self, scratch: &mut SecretScratch) -> Result<Self, InverseError> {
        let mut output = Self::ZERO;
        Self::inverse_into_in_timing(self, scratch, &mut output)?;
        Ok(output)
    }

    // laws: unverified -- runs Fp2 norm safegcd inversion over multi-limb arrays
    /// Writes the inverse of a secret element into `output`, for a caller that holds the timing
    /// mode.
    fn inverse_direct_into_in_timing(
        value: &Self,
        scratch: &mut SecretScratch,
        output: &mut Self,
    ) -> Result<(), InverseError> {
        Self::inverse_into_in_timing(value, scratch, output)
    }
}

impl Zeroize for Fp2 {
    // laws: unverified -- wipes Fp2 limbs through foreign zeroize crate
    fn zeroize(&mut self) {
        self.c0.zeroize();
        self.c1.zeroize();
    }
}

impl SecretScratch {
    /// Scratch of zeros.
    pub const ZERO: Self =
        Self { values: [Fp::ZERO; INVERSE_VALUES], field: field::SecretScratch::ZERO };
}

impl Zeroize for SecretScratch {
    // laws: unverified -- wipes Fp2 inversion scratch through foreign zeroize crate
    fn zeroize(&mut self) {
        for value in &mut self.values {
            value.zeroize();
        }
        self.field.zeroize();
    }
}

impl Drop for SecretScratch {
    // laws: unverified -- wipes Fp2 inversion scratch on drop via zeroize
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl ZeroizeOnDrop for SecretScratch {}

impl fmt::Debug for SecretScratch {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecretScratch(<redacted>)")
    }
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::format;

    use super::*;

    #[test]
    fn secret_scratch_debug_output_is_redacted() {
        assert_eq!(format!("{:?}", SecretScratch::ZERO), "SecretScratch(<redacted>)");
    }
}
