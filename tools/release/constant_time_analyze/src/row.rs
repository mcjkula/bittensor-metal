//! The rows of a timing capture: one measured operation each.

use core::fmt;

/// Number of rows a capture holds.
pub(crate) const ROW_COUNT: usize = 17;

/// Every row, in the order in which the rows are read and their failures listed.
pub(crate) const ROWS: [Row; ROW_COUNT] = [
    Row::PositiveControl,
    Row::TimingSafeEql,
    Row::TimingSafeSelect,
    Row::Ristretto255MulBase,
    Row::Ristretto255MulBaseSparse,
    Row::Secp256k1MulGenerator,
    Row::MlKem768Decaps,
    Row::TimelockFrReduceBe,
    Row::TimelockG2MulScalar,
    Row::TimelockG2MulScalarComb,
    Row::TimelockG2MulScalarZero,
    Row::TimelockG2MulScalarOne,
    Row::TimelockG2MulScalarCombZero,
    Row::TimelockG2MulScalarCombOne,
    Row::TimelockPairSecret,
    Row::TimelockAesGcmSeal,
    Row::TimelockG2MulScalarCombAffine,
];

/// Observations of one Pico 2 process for a row that measures a slow operation.
const PICO2_SLOW_OBSERVATIONS: usize = 8192;

/// Observations of one Pico 2 process for every other row.
const PICO2_OBSERVATIONS: usize = 256;

/// Processes of a Pico 2 capture.
pub(crate) const PICO2_PROCESSES: usize = 3;

/// Fewest observations of a row that measures a slow operation, over every Pico 2 process.
const PICO2_SLOW_MINIMUM: usize = PICO2_SLOW_OBSERVATIONS * PICO2_PROCESSES;

/// Fewest observations of every other row, over every Pico 2 process.
const PICO2_MINIMUM: usize = PICO2_OBSERVATIONS * PICO2_PROCESSES;

/// One measured operation of the timing harness.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Row {
    /// ML-KEM-768 decapsulation.
    MlKem768Decaps,
    /// A deliberate duration difference that the analysis must detect.
    PositiveControl,
    /// Ristretto255 multiplication by the base point.
    Ristretto255MulBase,
    /// Ristretto255 multiplication by the base point with a sparse scalar.
    Ristretto255MulBaseSparse,
    /// Elliptic-curve multiplication by the generator of secp256k1.
    Secp256k1MulGenerator,
    /// AES-GCM sealing of the timelock payload.
    TimelockAesGcmSeal,
    /// Reduction of a big-endian scalar modulo the BLS12-381 group order.
    TimelockFrReduceBe,
    /// G2 multiplication by a scalar.
    TimelockG2MulScalar,
    /// G2 multiplication by a scalar through the comb table.
    TimelockG2MulScalarComb,
    /// G2 multiplication by a scalar through the comb table, with an affine result.
    TimelockG2MulScalarCombAffine,
    /// G2 multiplication through the comb table by the scalar one.
    TimelockG2MulScalarCombOne,
    /// G2 multiplication through the comb table by the scalar zero.
    TimelockG2MulScalarCombZero,
    /// G2 multiplication by the scalar one.
    TimelockG2MulScalarOne,
    /// G2 multiplication by the scalar zero.
    TimelockG2MulScalarZero,
    /// The pairing with a secret argument.
    TimelockPairSecret,
    /// Constant-time equality of two byte strings.
    TimingSafeEql,
    /// Constant-time selection between two byte strings.
    TimingSafeSelect,
}

impl Row {
    /// The name of the row in capture file names and in the report.
    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::MlKem768Decaps => "ml_kem_768_decaps",
            Self::PositiveControl => "positive_control",
            Self::Ristretto255MulBase => "ristretto255_mul_base",
            Self::Ristretto255MulBaseSparse => "ristretto255_mul_base_sparse",
            Self::Secp256k1MulGenerator => "secp256k1_mul_generator",
            Self::TimelockAesGcmSeal => "timelock_aes_gcm_seal",
            Self::TimelockFrReduceBe => "timelock_fr_reduce_be",
            Self::TimelockG2MulScalar => "timelock_g2_mul_scalar",
            Self::TimelockG2MulScalarComb => "timelock_g2_mul_scalar_comb",
            Self::TimelockG2MulScalarCombAffine => "timelock_g2_mul_scalar_comb_affine",
            Self::TimelockG2MulScalarCombOne => "timelock_g2_mul_scalar_comb_one",
            Self::TimelockG2MulScalarCombZero => "timelock_g2_mul_scalar_comb_zero",
            Self::TimelockG2MulScalarOne => "timelock_g2_mul_scalar_one",
            Self::TimelockG2MulScalarZero => "timelock_g2_mul_scalar_zero",
            Self::TimelockPairSecret => "timelock_pair_secret",
            Self::TimingSafeEql => "timing_safe_eql",
            Self::TimingSafeSelect => "timing_safe_select",
        }
    }

    /// The observations one Pico 2 process records for the row.
    pub(crate) const fn pico2_observations(self) -> usize {
        match self {
            Self::MlKem768Decaps | Self::Ristretto255MulBase | Self::Ristretto255MulBaseSparse => {
                PICO2_SLOW_OBSERVATIONS
            }
            Self::PositiveControl
            | Self::Secp256k1MulGenerator
            | Self::TimelockAesGcmSeal
            | Self::TimelockFrReduceBe
            | Self::TimelockG2MulScalar
            | Self::TimelockG2MulScalarComb
            | Self::TimelockG2MulScalarCombAffine
            | Self::TimelockG2MulScalarCombOne
            | Self::TimelockG2MulScalarCombZero
            | Self::TimelockG2MulScalarOne
            | Self::TimelockG2MulScalarZero
            | Self::TimelockPairSecret
            | Self::TimingSafeEql
            | Self::TimingSafeSelect => PICO2_OBSERVATIONS,
        }
    }

    /// The fewest observations of the row over every Pico 2 process.
    pub(crate) const fn pico2_minimum_observations(self) -> usize {
        match self.pico2_observations() {
            PICO2_SLOW_OBSERVATIONS => PICO2_SLOW_MINIMUM,
            _ => PICO2_MINIMUM,
        }
    }
}

impl fmt::Display for Row {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// A set of rows: a flag for each row of [`ROWS`], in the same order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct RowSet {
    /// Whether the row at the same position of [`ROWS`] is in the set.
    pub members: [bool; ROW_COUNT],
}

impl RowSet {
    /// An empty set of rows.
    pub(crate) const EMPTY: Self = Self { members: [false; ROW_COUNT] };

    /// Whether the set holds no row.
    pub(crate) fn is_empty(&self) -> bool {
        !self.members.contains(&true)
    }

    /// Adds `row` to the set by matching its name against [`ROWS`].
    pub(crate) fn insert(&mut self, row: Row) {
        // reason: both arrays hold ROW_COUNT elements.
        for (&candidate, member) in ROWS.iter().zip(&mut self.members) {
            if candidate.name() == row.name() {
                *member = true;
                return;
            }
        }
    }
}

impl fmt::Display for RowSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut separator = "";
        // reason: both arrays hold ROW_COUNT elements.
        for (row, &member) in ROWS.iter().zip(&self.members) {
            if member {
                write!(f, "{separator}{row}")?;
                separator = ", ";
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_are_listed_once_each() {
        for (position, row) in ROWS.iter().enumerate() {
            let later = &ROWS[position + 1..];
            assert!(!later.contains(row), "{row} is listed twice");
        }
    }

    #[test]
    fn pico2_observations_are_larger_for_the_three_slow_rows() {
        let slow: Vec<Row> = ROWS
            .iter()
            .copied()
            .filter(|row| row.pico2_observations() == PICO2_SLOW_OBSERVATIONS)
            .collect();
        assert_eq!(
            slow,
            [Row::Ristretto255MulBase, Row::Ristretto255MulBaseSparse, Row::MlKem768Decaps]
        );
        assert_eq!(Row::PositiveControl.pico2_observations(), PICO2_OBSERVATIONS);
    }

    #[test]
    fn row_set_lists_its_rows_in_row_order() {
        let mut members = [false; ROW_COUNT];
        members[6] = true;
        members[1] = true;
        assert_eq!(format!("{}", RowSet { members }), "timing_safe_eql, ml_kem_768_decaps");
    }

    #[test]
    fn row_set_without_rows_is_empty() {
        let mut members = [false; ROW_COUNT];
        assert!(RowSet { members }.is_empty());
        members[0] = true;
        assert!(!RowSet { members }.is_empty());
    }
}
