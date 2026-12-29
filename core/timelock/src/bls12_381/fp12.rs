//! The quadratic extension Fp12 = Fp6\[w\] / (w^2 - v) of Fp6, where the
//! pairing takes its values.

use core::fmt;

use bittensor_crypto::hash::sha2::Sha256;
use bittensor_crypto::wipe;
use bittensor_timing::DataIndependentTiming;
use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::bls12_381::field::{self, InverseError, montgomery};
use crate::bls12_381::fp2::{self, Fp2, Fp2Double};
use crate::bls12_381::fp6::{self, Fp6};
use crate::bls12_381::jacobian::{SecretField as _, TimingArithmetic as _};

/// Bytes of the arkworks encoding of an element: twelve little-endian elements of Fp.
pub const ARK_BYTES: usize = 12 * field::FP_BYTES;

/// Elements of Fp6 in the scratch of the products and the inversion.
const SCRATCH_VALUES: usize = 3;

/// Number of `Fp2Double` accumulators holding an unreduced `Fp6` sparse product.
const FP6_COEFFICIENTS: usize = 3;

/// An element c0 + c1 w of Fp12.
#[derive(Debug, Clone, Copy)]
pub struct Fp12 {
    /// The coefficient of 1.
    pub c0: Fp6,
    /// The coefficient of w.
    pub c1: Fp6,
}

/// The scratch of the secret products, inversion and encoding in Fp12.
#[clippy::has_significant_drop]
pub struct SecretScratch {
    /// The intermediate values.
    values: [Fp6; SCRATCH_VALUES],
    /// The big-endian encoding of one element of Fp.
    encoded: [u8; field::FP_BYTES],
    /// The scratch of the inversion in Fp6.
    fp6: fp6::SecretScratch,
}

impl Fp12 {
    /// The multiplicative identity.
    pub const ONE: Self = Self { c0: Fp6::ONE, c1: Fp6::ZERO };
    /// The additive identity.
    pub const ZERO: Self = Self { c0: Fp6::ZERO, c1: Fp6::ZERO };

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Writes `value * (c0 + c1 v + c4 v w)`, the product with the sparse value of a line of the
    /// Miller loop, into `output`.
    // reason: acts as a timing barrier so no secret arithmetic moves past restoring DIT.
    #[inline(never)]
    pub fn mul_by_014_into(value: &Self, c0: &Fp2, c1: &Fp2, c4: &Fp2, output: &mut Self) {
        let _timing_guard = DataIndependentTiming::enable();
        Self::mul_by_014_into_in_timing(value, c0, c1, c4, output);
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Writes `value^2` into `output`.
    // reason: acts as a timing barrier so no secret arithmetic moves past restoring DIT.
    #[inline(never)]
    pub fn square_into(value: &Self, scratch: &mut SecretScratch, output: &mut Self) {
        let _timing_guard = DataIndependentTiming::enable();
        Self::square_into_in_timing(value, scratch, output);
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Writes the inverse of a secret element into `output`.
    // reason: acts as a timing barrier so no secret arithmetic moves past restoring DIT.
    #[inline(never)]
    pub fn inverse_into(
        value: &Self,
        scratch: &mut SecretScratch,
        output: &mut Self,
    ) -> Result<(), InverseError> {
        let _timing_guard = DataIndependentTiming::enable();
        Self::inverse_into_in_timing(value, scratch, output)
    }

    /// [`Fp12::mul_by_014_into`] for a caller that holds the timing mode, via sparse Karatsuba
    /// lazy reduction (39 `Fp` muls + 12 reductions instead of 72 `Fp` muls).
    // reason: keeps 5 Fp2Double accumulators out of Miller loop frames on Cortex-M33.
    #[inline(never)]
    pub(crate) fn mul_by_014_into_in_timing(
        value: &Self,
        c0: &Fp2,
        c1: &Fp2,
        c4: &Fp2,
        output: &mut Self,
    ) {
        let mut aa = [Fp2Double::ZERO; FP6_COEFFICIENTS];
        let mut scratch = [Fp2Double::ZERO; 2];
        fp6_mul_by_01_double_into(&value.c0, c0, c1, &mut scratch, &mut aa);
        let [aa0, aa1, aa2] = &mut aa;
        let [t0, t1] = &mut scratch;

        Fp2Double::mul_into(&value.c1.c0, c4, t0);
        *t1 = *aa2;
        t1.add_assign(t0);
        t1.reduce_into(&mut output.c0.c2);

        Fp2Double::mul_into(&value.c1.c1, c4, t1);
        aa2.add_assign(t1);
        t1.mul_by_nonresidue_assign();
        t1.add_assign(aa0);
        t1.reduce_into(&mut output.c0.c0);

        Fp2Double::mul_into(&value.c1.c2, c4, t1);
        t1.mul_by_nonresidue_assign();
        aa0.add_assign(t1);
        t1.add_assign(aa1);
        t1.reduce_into(&mut output.c0.c1);

        aa1.add_assign(t0);

        let mut c1_plus_c4 = Fp2::ZERO;
        let mut sum_a = Fp2::ZERO;
        let mut sum_b = Fp2::ZERO;
        Fp2::add_into_in_timing(c1, c4, &mut c1_plus_c4);
        Fp2::add_into_in_timing(&value.c0.c0, &value.c1.c0, &mut sum_a);
        Fp2Double::mul_into(&sum_a, c0, t0);
        Fp2::add_into_in_timing(&value.c0.c2, &value.c1.c2, &mut sum_b);
        Fp2Double::mul_into(&sum_b, &c1_plus_c4, t1);
        t1.mul_by_nonresidue_assign();
        t1.add_assign(t0);
        t1.sub_assign(aa0);
        t1.reduce_into(&mut output.c1.c0);

        Fp2Double::mul_into(&sum_b, c0, aa0);
        aa0.sub_assign(aa2);
        Fp2::add_into_in_timing(&value.c0.c1, &value.c1.c1, &mut sum_b);
        Fp2Double::mul_into(&sum_b, &c1_plus_c4, t1);
        aa0.add_assign(t1);
        aa0.reduce_into(&mut output.c1.c2);

        sum_a.add_assign_in_timing(&sum_b);
        c1_plus_c4.add_assign_in_timing(c0);
        Fp2Double::mul_into(&sum_a, &c1_plus_c4, aa0);
        aa0.sub_assign(t0);
        aa0.sub_assign(t1);
        aa0.sub_assign(aa1);
        aa0.reduce_into(&mut output.c1.c1);
    }

    /// [`Fp12::square_into`] for a caller that holds the timing mode.
    pub(crate) fn square_into_in_timing(
        value: &Self,
        scratch: &mut SecretScratch,
        output: &mut Self,
    ) {
        let [v0, v1, v2] = &mut scratch.values;
        Fp6::sub_into_in_timing(&value.c0, &value.c1, v0);
        Fp6::mul_by_nonresidue_into_in_timing(&value.c1, v1);
        Fp6::sub_into_in_timing(&value.c0, v1, v2);
        Fp6::mul_into_in_timing(&value.c0, &value.c1, v1);
        Fp6::mul_into_in_timing(v0, v2, &mut output.c0);
        Fp6::mul_by_nonresidue_into_in_timing(v1, v2);
        Fp6::add_into_in_timing(&output.c0, v2, v0);
        Fp6::add_into_in_timing(v0, v1, &mut output.c0);
        Fp6::add_into_in_timing(v1, v1, &mut output.c1);
    }

    /// [`Fp12::inverse_into`] for a caller that holds the timing mode.
    pub(crate) fn inverse_into_in_timing(
        value: &Self,
        scratch: &mut SecretScratch,
        output: &mut Self,
    ) -> Result<(), InverseError> {
        let [v0, v1, v2] = &mut scratch.values;
        Fp6::square_into_in_timing(&value.c0, v0);
        Fp6::square_into_in_timing(&value.c1, v1);
        Fp6::mul_by_nonresidue_into_in_timing(v1, v2);
        Fp6::sub_into_in_timing(v0, v2, v1);
        Fp6::inverse_into_in_timing(v1, &mut scratch.fp6, v2)?;
        Fp6::mul_into_in_timing(&value.c0, v2, &mut output.c0);
        Fp6::neg_into_in_timing(&value.c1, v0);
        Fp6::mul_into_in_timing(v0, v2, &mut output.c1);
        Ok(())
    }

    // laws: unverified -- compares multi-limb Montgomery coordinates via slice iterators
    /// Returns whether two elements are equal, after reading every limb of both.
    #[must_use]
    pub fn eql(&self, other: &Self) -> bool {
        self.c0.eql(&other.c0) & self.c1.eql(&other.c1)
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Writes the arkworks encoding of the element: its twelve coordinates in Fp, each as 48
    /// little-endian bytes, in the order c0.c0.c0, c0.c0.c1, c0.c1.c0, ..., c1.c2.c1.
    // reason: acts as a timing barrier so no secret arithmetic moves past restoring DIT.
    #[inline(never)]
    pub fn encode_ark(&self, scratch: &mut SecretScratch, output: &mut [u8; ARK_BYTES]) {
        let _timing_guard = DataIndependentTiming::enable();
        let (chunks, _) = output.as_chunks_mut::<{ field::FP_BYTES }>();
        let [a0, a1, a2, a3, a4, a5] = self.c0.coordinates();
        let [b0, b1, b2, b3, b4, b5] = self.c1.coordinates();
        // reason: the encoding holds one chunk per coordinate, twelve of each.
        for (chunk, element) in
            chunks.iter_mut().zip([a0, a1, a2, a3, a4, a5, b0, b1, b2, b3, b4, b5])
        {
            scratch.encoded = element.encode_in_timing();
            reverse_into(&scratch.encoded, chunk);
        }
    }

    /// Absorbs the arkworks encoding of the element into `output_hasher`, one coordinate at a time,
    /// so that the 576 bytes are never held together.
    // reason: acts as a timing barrier so no secret arithmetic moves past restoring DIT.
    #[inline(never)]
    pub(crate) fn absorb_ark(&self, scratch: &mut SecretScratch, output_hasher: &mut Sha256) {
        let _timing_guard = DataIndependentTiming::enable();
        let [a0, a1, a2, a3, a4, a5] = self.c0.coordinates();
        let [b0, b1, b2, b3, b4, b5] = self.c1.coordinates();
        for element in [a0, a1, a2, a3, a4, a5, b0, b1, b2, b3, b4, b5] {
            scratch.encoded = element.encode_in_timing();
            scratch.encoded.reverse();
            output_hasher.update(&scratch.encoded);
        }
        wipe::bytes(&mut scratch.encoded);
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Writes `self * other` into `self`.
    // reason: acts as a timing barrier so no secret arithmetic moves past restoring DIT.
    #[inline(never)]
    pub fn mul_assign(&mut self, other: &Self, scratch: &mut SecretScratch) {
        let _timing_guard = DataIndependentTiming::enable();
        self.mul_assign_in_timing(other, scratch);
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Replaces `self` by its conjugate c0 - c1 w.
    // reason: acts as a timing barrier so no secret arithmetic moves past restoring DIT.
    #[inline(never)]
    pub fn conjugate_assign(&mut self) {
        let _timing_guard = DataIndependentTiming::enable();
        self.conjugate_assign_in_timing();
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Writes `selected` into `self` when the low bit of `on` is 1 and keeps `self` when it is 0,
    /// with no branch.
    // reason: acts as a timing barrier so no secret arithmetic moves past restoring DIT.
    #[inline(never)]
    pub fn select_assign(&mut self, on: u64, selected: &Self) {
        let _timing_guard = DataIndependentTiming::enable();
        self.select_assign_in_timing(on, selected);
    }

    /// [`Fp12::mul_assign`] for a caller that holds the timing mode (Karatsuba: 54 `Fp` muls).
    pub(crate) fn mul_assign_in_timing(&mut self, other: &Self, scratch: &mut SecretScratch) {
        let [v0, v1, v2] = &mut scratch.values;
        Fp6::mul_into_in_timing(&self.c0, &other.c0, v0);
        Fp6::mul_into_in_timing(&self.c1, &other.c1, v1);
        Fp6::add_into_in_timing(&self.c0, &self.c1, v2);
        Fp6::add_into_in_timing(&other.c0, &other.c1, &mut self.c0);
        Fp6::mul_into_in_timing(v2, &self.c0, &mut self.c1);
        Fp6::sub_into_in_timing(&self.c1, v0, v2);
        Fp6::sub_into_in_timing(v2, v1, &mut self.c1);
        Fp6::mul_by_nonresidue_into_in_timing(v1, v2);
        Fp6::add_into_in_timing(v0, v2, &mut self.c0);
    }

    /// [`Fp12::conjugate_assign`] for a caller that holds the timing mode.
    pub(crate) fn conjugate_assign_in_timing(&mut self) {
        for element in self.c1.coordinates_mut() {
            *element = element.neg_in_timing();
        }
    }

    /// [`Fp12::select_assign`] for a caller that holds the timing mode.
    pub(crate) fn select_assign_in_timing(&mut self, on: u64, selected: &Self) {
        let mask = montgomery::select_mask(on);
        self.c0.c0.select_assign_mask_in_timing(mask, &selected.c0.c0);
        self.c0.c1.select_assign_mask_in_timing(mask, &selected.c0.c1);
        self.c0.c2.select_assign_mask_in_timing(mask, &selected.c0.c2);
        self.c1.c0.select_assign_mask_in_timing(mask, &selected.c1.c0);
        self.c1.c1.select_assign_mask_in_timing(mask, &selected.c1.c1);
        self.c1.c2.select_assign_mask_in_timing(mask, &selected.c1.c2);
    }
}

/// Computes the unreduced Karatsuba product of `value: Fp6` with sparse `c0 + c1 * v`
/// (5 `Fp2Double::mul_into` = 15 `Fp` muls, 0 reductions) into `output`, reusing `scratch`.
fn fp6_mul_by_01_double_into(
    value: &Fp6,
    c0: &Fp2,
    c1: &Fp2,
    scratch: &mut [Fp2Double; 2],
    output: &mut [Fp2Double; FP6_COEFFICIENTS],
) {
    let [out0, out1, out2] = output;
    let [t0, t1] = scratch;
    Fp2Double::mul_into(&value.c0, c0, t0);
    Fp2Double::mul_into(&value.c1, c1, t1);
    let sum_a = value.c0.add_in_timing(&value.c1);
    let sum_b = c0.add_in_timing(c1);
    Fp2Double::mul_into(&sum_a, &sum_b, out1);
    out1.sub_assign(t0);
    out1.sub_assign(t1);
    Fp2Double::mul_into(&value.c2, c1, out0);
    out0.mul_by_nonresidue_assign();
    out0.add_assign(t0);
    Fp2Double::mul_into(&value.c2, c0, out2);
    out2.add_assign(t1);
}

impl Zeroize for Fp12 {
    // laws: unverified -- wipes Fp12 limbs through foreign zeroize crate
    fn zeroize(&mut self) {
        self.c0.zeroize();
        self.c1.zeroize();
    }
}

impl SecretScratch {
    /// Scratch of zeros.
    pub const ZERO: Self = Self {
        values: [Fp6::ZERO; SCRATCH_VALUES],
        encoded: [0; field::FP_BYTES],
        fp6: fp6::SecretScratch::ZERO,
    };

    /// The scratch of an inversion in Fp2.
    pub(crate) const fn fp2(&mut self) -> &mut fp2::SecretScratch {
        self.fp6.fp2()
    }
}

impl Zeroize for SecretScratch {
    // laws: unverified -- wipes Fp12 scratch through foreign zeroize crate
    fn zeroize(&mut self) {
        for value in &mut self.values {
            value.zeroize();
        }
        wipe::bytes(&mut self.encoded);
        self.fp6.zeroize();
    }
}

impl Drop for SecretScratch {
    // laws: unverified -- wipes Fp12 scratch on drop via zeroize
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl ZeroizeOnDrop for SecretScratch {}

/// Writes `value` into `output` in reverse byte order.
// reason: kept out of line so that each byte is moved once, through the timing barrier, for an
// unknown operand.
#[inline(never)]
fn reverse_into(value: &[u8; field::FP_BYTES], output: &mut [u8; field::FP_BYTES]) {
    // reason: both arrays hold 48 bytes by their types.
    for (byte, source) in output.iter_mut().zip(value.iter().rev()) {
        *byte = bittensor_timing::opaque(*source);
    }
}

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
