//! The cubic extension Fp6 = Fp2\[v\] / (v^3 - (u + 1)) of Fp2.

use core::fmt;

use bittensor_timing::DataIndependentTiming;
use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::bls12_381::field::{Fp, InverseError};
use crate::bls12_381::fp2::{self, Fp2, Fp2Double};
use crate::bls12_381::jacobian::{PublicField as _, SecretField as _, TimingArithmetic as _};

/// Coordinates in Fp of an element of Fp6.
const COORDINATES: usize = 6;

/// Elements of Fp2 in the scratch of a secret inversion.
const INVERSE_VALUES: usize = 6;

/// An element c0 + c1 v + c2 v^2 of Fp6.
#[derive(Debug, Clone, Copy)]
pub struct Fp6 {
    /// The coefficient of 1.
    pub c0: Fp2,
    /// The coefficient of v.
    pub c1: Fp2,
    /// The coefficient of v^2.
    pub c2: Fp2,
}

/// The scratch of a secret inversion in Fp6.
#[clippy::has_significant_drop]
pub struct SecretScratch {
    /// The intermediate values.
    values: [Fp2; INVERSE_VALUES],
    /// The scratch of the inversion in Fp2.
    fp2: fp2::SecretScratch,
}

impl Fp6 {
    /// The multiplicative identity.
    pub const ONE: Self = Self { c0: Fp2::ONE, c1: Fp2::ZERO, c2: Fp2::ZERO };
    /// The additive identity.
    pub const ZERO: Self = Self { c0: Fp2::ZERO, c1: Fp2::ZERO, c2: Fp2::ZERO };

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

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns `selected` when the low bit of `on` is 1 and `other` when it is 0, with no branch.
    // reason: acts as a timing barrier so no secret arithmetic moves past restoring DIT.
    #[inline(never)]
    #[must_use]
    pub fn select_secret(on: u64, selected: &Self, other: &Self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        Self::select_in_timing(on, selected, other)
    }

    /// Writes `left + right` into `output`, for a caller that holds the timing mode.
    pub(crate) fn add_into_in_timing(left: &Self, right: &Self, output: &mut Self) {
        Fp2::add_into_in_timing(&left.c0, &right.c0, &mut output.c0);
        Fp2::add_into_in_timing(&left.c1, &right.c1, &mut output.c1);
        Fp2::add_into_in_timing(&left.c2, &right.c2, &mut output.c2);
    }

    /// Writes `left - right` into `output`, for a caller that holds the timing mode.
    pub(crate) fn sub_into_in_timing(left: &Self, right: &Self, output: &mut Self) {
        Fp2::sub_into_in_timing(&left.c0, &right.c0, &mut output.c0);
        Fp2::sub_into_in_timing(&left.c1, &right.c1, &mut output.c1);
        Fp2::sub_into_in_timing(&left.c2, &right.c2, &mut output.c2);
    }

    /// Writes `-value` into `output`, for a caller that holds the timing mode.
    pub(crate) fn neg_into_in_timing(value: &Self, output: &mut Self) {
        output.c0 = value.c0.neg_in_timing();
        output.c1 = value.c1.neg_in_timing();
        output.c2 = value.c2.neg_in_timing();
    }

    /// [`Fp6::mul`] for a caller that holds the timing mode, via Karatsuba lazy reduction
    /// (18 `Fp` muls + 6 reductions instead of 36 `Fp` muls).
    // reason: keeps 4 Fp2Double accumulators out of Fp12 caller frames on Cortex-M33.
    #[inline(never)]
    pub(crate) fn mul_into_in_timing(left: &Self, right: &Self, output: &mut Self) {
        let mut a_a = Fp2Double::ZERO;
        let mut b_b = Fp2Double::ZERO;
        let mut c_c = Fp2Double::ZERO;
        let mut cross = Fp2Double::ZERO;
        Fp2Double::mul_into(&left.c0, &right.c0, &mut a_a);
        Fp2Double::mul_into(&left.c1, &right.c1, &mut b_b);
        Fp2Double::mul_into(&left.c2, &right.c2, &mut c_c);

        let mut sum_left = Fp2::ZERO;
        let mut sum_right = Fp2::ZERO;
        Fp2::add_into_in_timing(&left.c1, &left.c2, &mut sum_left);
        Fp2::add_into_in_timing(&right.c1, &right.c2, &mut sum_right);
        Fp2Double::mul_into(&sum_left, &sum_right, &mut cross);
        cross.sub_assign(&b_b);
        cross.sub_assign(&c_c);
        cross.mul_by_nonresidue_assign();
        cross.add_assign(&a_a);
        cross.reduce_into(&mut output.c0);

        Fp2::add_into_in_timing(&left.c0, &left.c2, &mut sum_left);
        Fp2::add_into_in_timing(&right.c0, &right.c2, &mut sum_right);
        Fp2Double::mul_into(&sum_left, &sum_right, &mut cross);
        cross.sub_assign(&a_a);
        cross.sub_assign(&c_c);
        cross.add_assign(&b_b);
        cross.reduce_into(&mut output.c2);

        Fp2::add_into_in_timing(&left.c0, &left.c1, &mut sum_left);
        Fp2::add_into_in_timing(&right.c0, &right.c1, &mut sum_right);
        Fp2Double::mul_into(&sum_left, &sum_right, &mut cross);
        cross.sub_assign(&a_a);
        cross.sub_assign(&b_b);
        c_c.mul_by_nonresidue_assign();
        cross.add_assign(&c_c);
        cross.reduce_into(&mut output.c1);
    }

    /// Writes `value^2` into `output` via Chung-Hasan CH-SQR2 (12 `Fp` muls instead of 36), for a
    /// caller that holds the timing mode.
    pub(crate) fn square_into_in_timing(value: &Self, output: &mut Self) {
        let s0 = value.c0.square_in_timing();
        let ab = value.c0.mul_in_timing(&value.c1);
        let s1 = ab.add_in_timing(&ab);
        let s2 = value.c0.sub_in_timing(&value.c1).add_in_timing(&value.c2).square_in_timing();
        let bc = value.c1.mul_in_timing(&value.c2);
        let s3 = bc.add_in_timing(&bc);
        let s4 = value.c2.square_in_timing();

        output.c0 = s0.add_in_timing(&s3.mul_by_nonresidue_in_timing());
        output.c1 = s1.add_in_timing(&s4.mul_by_nonresidue_in_timing());
        output.c2 = s1.add_in_timing(&s2).add_in_timing(&s3).sub_in_timing(&s0).sub_in_timing(&s4);
    }

    /// Writes `value * v` into `output`, for a caller that holds the timing mode.
    pub(crate) fn mul_by_nonresidue_into_in_timing(value: &Self, output: &mut Self) {
        Fp2::mul_by_nonresidue_into_in_timing(&value.c2, &mut output.c0);
        output.c1 = value.c0;
        output.c2 = value.c1;
    }

    /// [`Fp6::inverse_secret_into`] for a caller that holds the timing mode. Each intermediate
    /// value is written in place into the scratch.
    pub(crate) fn inverse_into_in_timing(
        value: &Self,
        scratch: &mut SecretScratch,
        output: &mut Self,
    ) -> Result<(), InverseError> {
        let [v0, v1, v2, v3, v4, v5] = &mut scratch.values;
        Fp2::square_into_in_timing(&value.c0, v3);
        Fp2::mul_into_in_timing(&value.c1, &value.c2, v5);
        Fp2::mul_by_nonresidue_into_in_timing(v5, v4);
        Fp2::sub_into_in_timing(v3, v4, v0);

        Fp2::square_into_in_timing(&value.c2, v3);
        Fp2::mul_by_nonresidue_into_in_timing(v3, v4);
        Fp2::mul_into_in_timing(&value.c0, &value.c1, v5);
        Fp2::sub_into_in_timing(v4, v5, v1);

        Fp2::square_into_in_timing(&value.c1, v3);
        Fp2::mul_into_in_timing(&value.c0, &value.c2, v5);
        Fp2::sub_into_in_timing(v3, v5, v2);

        Fp2::mul_into_in_timing(&value.c2, v1, v3);
        Fp2::mul_into_in_timing(&value.c1, v2, v4);
        Fp2::add_into_in_timing(v3, v4, v5);
        Fp2::mul_by_nonresidue_into_in_timing(v5, v4);
        Fp2::mul_into_in_timing(&value.c0, v0, v3);
        Fp2::add_into_in_timing(v3, v4, v5);
        Fp2::inverse_into_in_timing(v5, &mut scratch.fp2, v4)?;

        Fp2::mul_into_in_timing(v0, v4, &mut output.c0);
        Fp2::mul_into_in_timing(v1, v4, &mut output.c1);
        Fp2::mul_into_in_timing(v2, v4, &mut output.c2);
        Ok(())
    }

    /// [`Fp6::select_secret`] for a caller that holds the timing mode.
    pub(crate) fn select_in_timing(on: u64, selected: &Self, other: &Self) -> Self {
        Self {
            c0: Fp2::select_in_timing(on, &selected.c0, &other.c0),
            c1: Fp2::select_in_timing(on, &selected.c1, &other.c1),
            c2: Fp2::select_in_timing(on, &selected.c2, &other.c2),
        }
    }

    // laws: unverified -- compares multi-limb Montgomery coordinates via slice iterators
    /// Returns whether two elements are equal, after reading every limb of both.
    #[must_use]
    pub fn eql(&self, other: &Self) -> bool {
        self.c0.eql(&other.c0) & self.c1.eql(&other.c1) & self.c2.eql(&other.c2)
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns `self + other`.
    // reason: acts as a timing barrier so no secret arithmetic moves past restoring DIT.
    #[inline(never)]
    #[must_use]
    pub fn add(&self, other: &Self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        self.add_in_timing(other)
    }

    /// [`Fp6::add`] for a caller that holds the timing mode.
    pub(crate) fn add_in_timing(&self, other: &Self) -> Self {
        Self {
            c0: self.c0.add_in_timing(&other.c0),
            c1: self.c1.add_in_timing(&other.c1),
            c2: self.c2.add_in_timing(&other.c2),
        }
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns `self - other`.
    // reason: acts as a timing barrier so no secret arithmetic moves past restoring DIT.
    #[inline(never)]
    #[must_use]
    pub fn sub(&self, other: &Self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        self.sub_in_timing(other)
    }

    /// [`Fp6::sub`] for a caller that holds the timing mode.
    pub(crate) fn sub_in_timing(&self, other: &Self) -> Self {
        Self {
            c0: self.c0.sub_in_timing(&other.c0),
            c1: self.c1.sub_in_timing(&other.c1),
            c2: self.c2.sub_in_timing(&other.c2),
        }
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns `-self`.
    // reason: acts as a timing barrier so no secret arithmetic moves past restoring DIT.
    #[inline(never)]
    #[must_use]
    pub fn neg(&self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        self.neg_in_timing()
    }

    /// [`Fp6::neg`] for a caller that holds the timing mode.
    pub(crate) fn neg_in_timing(&self) -> Self {
        Self {
            c0: self.c0.neg_in_timing(),
            c1: self.c1.neg_in_timing(),
            c2: self.c2.neg_in_timing(),
        }
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns `self * other`.
    // reason: acts as a timing barrier so no secret arithmetic moves past restoring DIT.
    #[inline(never)]
    #[must_use]
    pub fn mul(&self, other: &Self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        self.mul_in_timing(other)
    }

    /// [`Fp6::mul`] for a caller that holds the timing mode.
    pub(crate) fn mul_in_timing(&self, other: &Self) -> Self {
        let mut product = Self::ZERO;
        Self::mul_into_in_timing(self, other, &mut product);
        product
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns `self^2`.
    // reason: acts as a timing barrier so no secret arithmetic moves past restoring DIT.
    #[inline(never)]
    #[must_use]
    pub fn square(&self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        let mut output = Self::ZERO;
        Self::square_into_in_timing(self, &mut output);
        output
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns `self * v`.
    // reason: acts as a timing barrier so no secret arithmetic moves past restoring DIT.
    #[inline(never)]
    #[must_use]
    pub fn mul_by_nonresidue(&self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        self.mul_by_nonresidue_in_timing()
    }

    /// [`Fp6::mul_by_nonresidue`] for a caller that holds the timing mode.
    pub(crate) fn mul_by_nonresidue_in_timing(&self) -> Self {
        Self { c0: self.c2.mul_by_nonresidue_in_timing(), c1: self.c0, c2: self.c1 }
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns `self * scalar` for an element `scalar` of Fp2.
    // reason: acts as a timing barrier so no secret arithmetic moves past restoring DIT.
    #[inline(never)]
    #[must_use]
    pub fn mul_by_fp2(&self, scalar: &Fp2) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        Self {
            c0: self.c0.mul_in_timing(scalar),
            c1: self.c1.mul_in_timing(scalar),
            c2: self.c2.mul_in_timing(scalar),
        }
    }

    /// The six coordinates in Fp, as arkworks orders them.
    pub(crate) const fn coordinates(&self) -> [&Fp; COORDINATES] {
        [&self.c0.c0, &self.c0.c1, &self.c1.c0, &self.c1.c1, &self.c2.c0, &self.c2.c1]
    }

    /// The six coordinates in Fp, as places to write.
    pub(crate) const fn coordinates_mut(&mut self) -> [&mut Fp; COORDINATES] {
        let Self {
            c0: Fp2 { c0: a0, c1: a1 },
            c1: Fp2 { c0: b0, c1: b1 },
            c2: Fp2 { c0: e0, c1: e1 },
        } = self;
        [a0, a1, b0, b1, e0, e1]
    }
}

impl Zeroize for Fp6 {
    // laws: unverified -- wipes Fp6 limbs through foreign zeroize crate
    fn zeroize(&mut self) {
        self.c0.zeroize();
        self.c1.zeroize();
        self.c2.zeroize();
    }
}

impl SecretScratch {
    /// Scratch of zeros.
    pub const ZERO: Self =
        Self { values: [Fp2::ZERO; INVERSE_VALUES], fp2: fp2::SecretScratch::ZERO };

    /// The scratch of the inversion in Fp2.
    pub(crate) const fn fp2(&mut self) -> &mut fp2::SecretScratch {
        &mut self.fp2
    }
}

impl Zeroize for SecretScratch {
    // laws: unverified -- wipes Fp6 inversion scratch through foreign zeroize crate
    fn zeroize(&mut self) {
        for value in &mut self.values {
            value.zeroize();
        }
        self.fp2.zeroize();
    }
}

impl Drop for SecretScratch {
    // laws: unverified -- wipes Fp6 inversion scratch on drop via zeroize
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
