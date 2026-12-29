//! Subtensor weight derivation benchmarks across small, high-UID and full-domain inputs.

use bittensor_subtensor::weights::{self, Constraint};
use bittensor_weights::{Uid, Weight};

use crate::cases::crypto;
use crate::error::BenchError;
use crate::measure;

/// Full 16-bit UID domain size (`65,536`).
pub(crate) const FULL_DOMAIN_COUNT: usize = 65_536;

/// Small weight derivation slice length.
pub(crate) const SMALL_COUNT: usize = 3;

/// Bit shift separating the UID and weight in the observation accumulator.
const UID_SHIFT: u32 = 16;

/// Largest 16-bit weight value widened to `u64`.
const MAX_WEIGHT_U64: u64 = 65_535;

/// Prepared heap-allocated buffers for weight derivation benchmarks.
pub(crate) struct WeightsFixture {
    /// Input UIDs `0..=65535`.
    uids: Vec<Uid>,
    /// Input weights (all `1`).
    values: Vec<Weight>,
    /// Reusable derived UID output buffer.
    out_uids: Vec<Uid>,
    /// Reusable derived weight output buffer.
    out_values: Vec<Weight>,
    /// Heap-allocated duplicate-detection scratch bitmap.
    scratch: Box<[u8; weights::DERIVE_SCRATCH_BYTES]>,
}

impl WeightsFixture {
    /// Allocates and populates the full-domain UID and weight arrays.
    pub(crate) fn prepare() -> Self {
        let mut uids = Vec::with_capacity(FULL_DOMAIN_COUNT);
        for index in 0..FULL_DOMAIN_COUNT {
            uids.push(Uid { value: u16::try_from(index).unwrap_or(u16::MAX) });
        }
        Self {
            uids,
            values: vec![Weight { value: 1 }; FULL_DOMAIN_COUNT],
            out_uids: vec![Uid { value: 0 }; FULL_DOMAIN_COUNT],
            out_values: vec![Weight { value: 0 }; FULL_DOMAIN_COUNT],
            scratch: Box::new([0_u8; weights::DERIVE_SCRATCH_BYTES]),
        }
    }

    /// Computes the exact expected observation checksum for a contiguous UID window.
    pub(crate) const fn expected_observation(offset: u64, length: u64, operations: u64) -> u64 {
        let uid_sum = length
            .wrapping_mul(2_u64.wrapping_mul(offset).wrapping_add(length).wrapping_sub(1))
            / 2;
        let per_op = (uid_sum << UID_SHIFT).wrapping_add(length.wrapping_mul(MAX_WEIGHT_U64));
        per_op.wrapping_mul(operations)
    }

    /// Runs `subtensor.weights.derive.small`.
    pub(crate) fn small(&mut self) -> Result<u64, BenchError> {
        self.derive_window(0, SMALL_COUNT, crypto::MICRO_ITERATIONS)
    }

    /// Runs `subtensor.weights.derive.high_uid`.
    pub(crate) fn high_uid(&mut self) -> Result<u64, BenchError> {
        self.derive_window(FULL_DOMAIN_COUNT - SMALL_COUNT, SMALL_COUNT, crypto::MICRO_ITERATIONS)
    }

    /// Runs `subtensor.weights.derive.full_domain`.
    pub(crate) fn full_domain(&mut self) -> Result<u64, BenchError> {
        self.derive_window(0, FULL_DOMAIN_COUNT, 1)
    }

    /// Derives `length` weights starting at `offset` for `operations` iterations.
    fn derive_window(
        &mut self,
        offset: usize,
        length: usize,
        operations: u64,
    ) -> Result<u64, BenchError> {
        let end = offset.checked_add(length).ok_or(BenchError::InvalidFixture)?;
        let constraint = Constraint { max_weight_limit: u16::MAX, min_allowed_weights: 0 };
        let mut observed: u64 = 0;
        for _ in 0..operations {
            let in_uids = self.uids.get(offset..end).ok_or(BenchError::InvalidFixture)?;
            let in_values = self.values.get(offset..end).ok_or(BenchError::InvalidFixture)?;
            let out_uids = self.out_uids.get_mut(..length).ok_or(BenchError::InvalidFixture)?;
            let out_values = self.out_values.get_mut(..length).ok_or(BenchError::InvalidFixture)?;
            weights::derive(
                measure::opaque(in_uids),
                measure::opaque(in_values),
                constraint,
                &mut self.scratch,
                out_uids,
                out_values,
            )
            .map_err(|_failed| BenchError::InvalidOperation)?;
            let observed_uids = measure::opaque(out_uids);
            let observed_values = measure::opaque(out_values);
            // reason: `observed_uids` and `observed_values` were both cut to `length`.
            for (uid, weight) in observed_uids.iter().zip(observed_values.iter()) {
                let packed = (u64::from(uid.value) << UID_SHIFT) | u64::from(weight.value);
                observed = observed.wrapping_add(packed);
            }
        }
        Ok(observed)
    }
}
