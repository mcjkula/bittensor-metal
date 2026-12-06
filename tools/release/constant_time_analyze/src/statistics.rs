//! Python's exact float sum and Welch's t statistic, with the operations in the order in which
//! `constant_time_analyze.py` performs them.

use core::cmp::Ordering;
use core::mem;

use crate::row::Row;
use crate::{RunError, cast};

/// Number of cuts of the observations that the report holds.
pub(crate) const CROP_COUNT: usize = 4;

/// Every cut, in the order of their labels in the report.
pub(crate) const CROPS: [Crop; CROP_COUNT] =
    [Crop::Full, Crop::Upper95, Crop::Upper99, Crop::Upper995];

/// Fewest observations a class keeps after a cut.
const CROP_FLOOR: usize = 2;

/// Fraction of each class that [`Crop::Upper95`] keeps.
const UPPER_95: f64 = 0.95;

/// Fraction of each class that [`Crop::Upper99`] keeps.
const UPPER_99: f64 = 0.99;

/// Fraction of each class that [`Crop::Upper995`] keeps.
const UPPER_995: f64 = 0.995;

/// Distance in standard errors at which the positive control counts as detected.
const CONTROL_THRESHOLD: f64 = 10.0;

/// Distance in standard errors at which a measured row fails.
const ROW_THRESHOLD: f64 = 4.5;

/// Factor that doubles the low part of a sum, to round half to even across partials.
const DOUBLING: f64 = 2.0;

/// One cut of the observations: all of them, or the fastest fraction of each class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Crop {
    /// Every observation.
    Full,
    /// The fastest 95 percent.
    Upper95,
    /// The fastest 99 percent.
    Upper99,
    /// The fastest 99.5 percent.
    Upper995,
}

impl Crop {
    /// The label of the cut in the report.
    pub(crate) const fn label(self) -> &'static str {
        match self {
            Self::Full => "full",
            Self::Upper95 => "upper_0.95",
            Self::Upper99 => "upper_0.99",
            Self::Upper995 => "upper_0.995",
        }
    }

    /// The fraction of each class the cut keeps, or `None` for the whole class.
    const fn fraction(self) -> Option<f64> {
        match self {
            Self::Full => None,
            Self::Upper95 => Some(UPPER_95),
            Self::Upper99 => Some(UPPER_99),
            Self::Upper995 => Some(UPPER_995),
        }
    }
}

/// The comparison of two classes after one cut.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Outcome {
    /// Both classes are constant: no statistic exists.
    Constant {
        /// First observation of class 0 less the first of class 1, in nanoseconds.
        difference: i128,
    },
    /// The classes vary: Welch's statistic applies.
    Welch {
        /// Mean of class 0 less the mean of class 1, in nanoseconds.
        difference: f64,
        /// Standard error of the difference, in nanoseconds.
        standard_error: f64,
        /// The difference divided by its standard error.
        statistic: f64,
    },
}

impl Outcome {
    /// The name of the comparison in the report.
    pub(crate) const fn comparison(&self) -> &'static str {
        match *self {
            Self::Constant { difference: 0 } => "equal_constant_samples",
            Self::Constant { difference: _ } => "different_constant_samples",
            Self::Welch { difference: _, standard_error: _, statistic: _ } => "welch",
        }
    }

    /// Whether the outcome shows a duration difference at `threshold` standard errors.
    pub(crate) fn has_signal(&self, threshold: f64) -> bool {
        match *self {
            Self::Constant { difference } => difference != 0,
            Self::Welch { difference: _, standard_error: _, statistic } => {
                statistic.abs() >= threshold
            }
        }
    }
}

/// The distance in standard errors at which a row counts as showing a duration difference.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Threshold {
    /// The positive control's: Python's integer 10.
    Control,
    /// Every other row's: Python's float 4.5.
    Row,
}

impl Threshold {
    /// The distance in standard errors.
    pub(crate) const fn distance(self) -> f64 {
        match self {
            Self::Control => CONTROL_THRESHOLD,
            Self::Row => ROW_THRESHOLD,
        }
    }
}

/// The statistics of one row over the observations of every process.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct RowReport {
    /// Observations of class 0.
    pub class_0: usize,
    /// Mean of class 0, in nanoseconds.
    pub class_0_mean: f64,
    /// Observations of class 1.
    pub class_1: usize,
    /// Mean of class 1, in nanoseconds.
    pub class_1_mean: f64,
    /// Observations of both classes.
    pub observations: usize,
    /// The comparison after each cut of [`CROPS`], in the same order.
    pub outcomes: [Outcome; CROP_COUNT],
    /// The row the statistics describe.
    pub row: Row,
}

impl RowReport {
    /// Whether any cut shows a duration difference at the threshold of the row.
    pub(crate) fn has_signal(&self) -> bool {
        let distance = self.threshold().distance();
        self.outcomes.iter().any(|outcome| outcome.has_signal(distance))
    }

    /// The largest magnitude of Welch's statistic over the cuts, or `None` when no cut has one.
    pub(crate) fn max_abs_welch(&self) -> Option<f64> {
        let mut largest: Option<f64> = None;
        for outcome in &self.outcomes {
            if let Outcome::Welch { difference: _, standard_error: _, statistic } = *outcome {
                let magnitude = statistic.abs();
                largest = match largest {
                    Some(current) if current >= magnitude => Some(current),
                    Some(_) | None => Some(magnitude),
                };
            }
        }
        largest
    }

    /// The threshold of the row.
    pub(crate) const fn threshold(&self) -> Threshold {
        match self.row {
            Row::PositiveControl => Threshold::Control,
            Row::MlKem768Decaps
            | Row::Ristretto255MulBase
            | Row::Ristretto255MulBaseSparse
            | Row::Secp256k1MulGenerator
            | Row::TimelockAesGcmSeal
            | Row::TimelockFrReduceBe
            | Row::TimelockG2MulScalar
            | Row::TimelockG2MulScalarComb
            | Row::TimelockG2MulScalarCombAffine
            | Row::TimelockG2MulScalarCombOne
            | Row::TimelockG2MulScalarCombZero
            | Row::TimelockG2MulScalarOne
            | Row::TimelockG2MulScalarZero
            | Row::TimelockPairSecret
            | Row::TimingSafeEql
            | Row::TimingSafeSelect => Threshold::Row,
        }
    }
}

/// The mean and the sample variance of one class.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Moments {
    /// Number of observations, as a float.
    count: f64,
    /// Mean of the observations.
    mean: f64,
    /// Sample variance of the observations, divided by one less than their number.
    variance: f64,
}

/// Reusable scratch buffers for sorting classes and computing exact float sums.
#[derive(Debug)]
pub(crate) struct Scratch {
    /// Next-pass partial sums for Shewchuk's summation.
    next: Vec<f64>,
    /// Active partial sums for Shewchuk's summation.
    partials: Vec<f64>,
    /// Sorted copy of class 0 for cropped cuts.
    sorted_0: Vec<u64>,
    /// Sorted copy of class 1 for cropped cuts.
    sorted_1: Vec<u64>,
}

impl Scratch {
    /// Empty scratch buffers with no allocated memory.
    pub(crate) const EMPTY: Self =
        Self { next: Vec::new(), partials: Vec::new(), sorted_0: Vec::new(), sorted_1: Vec::new() };
}

/// The outcome and class means of one Welch comparison.
#[derive(Debug, Clone, Copy, PartialEq)]
struct WelchComparison {
    /// Mean of class 0, in nanoseconds.
    left_mean: f64,
    /// Comparison outcome.
    outcome: Outcome,
    /// Mean of class 1, in nanoseconds.
    right_mean: f64,
}

/// Computes the statistics of `row` from the two classes of its observations, reusing `scratch`.
pub(crate) fn row_report(
    row: Row,
    class_0: &[u64],
    class_1: &[u64],
    scratch: &mut Scratch,
) -> Result<RowReport, RunError> {
    scratch.sorted_0.clear();
    scratch.sorted_0.extend_from_slice(class_0);
    scratch.sorted_0.sort_unstable();
    scratch.sorted_1.clear();
    scratch.sorted_1.extend_from_slice(class_1);
    scratch.sorted_1.sort_unstable();
    let full = welch_comparison(row, class_0, class_1, &mut scratch.partials, &mut scratch.next)?;
    let mut outcomes = [full.outcome; CROP_COUNT];
    // reason: `CROPS[0]` is `Crop::Full`, already computed above; the rest align 1-to-1.
    for (outcome, crop) in outcomes.iter_mut().zip(CROPS).skip(1) {
        let left = cropped(class_0, &scratch.sorted_0, crop)?;
        let right = cropped(class_1, &scratch.sorted_1, crop)?;
        *outcome = welch(row, left, right, &mut scratch.partials, &mut scratch.next)?;
    }
    Ok(RowReport {
        class_0: class_0.len(),
        class_0_mean: full.left_mean,
        class_1: class_1.len(),
        class_1_mean: full.right_mean,
        observations: observations(class_0, class_1),
        outcomes,
        row,
    })
}

/// The number of observations of both classes.
pub(crate) const fn observations(class_0: &[u64], class_1: &[u64]) -> usize {
    #[expect(
        clippy::arithmetic_side_effects,
        reason = "each class is a slice of 8-byte values, so each length is below usize::MAX / 8"
    )]
    let total = class_0.len() + class_1.len();
    total
}

/// The observations a cut keeps: all of `values`, or the fastest part of `sorted`, which holds the
/// same observations in ascending order.
fn cropped<'values>(
    values: &'values [u64],
    sorted: &'values [u64],
    crop: Crop,
) -> Result<&'values [u64], RunError> {
    let Some(fraction) = crop.fraction() else { return Ok(values) };
    let kept = cast::truncate_f64_to_usize(len_to_f64(sorted.len()) * fraction)?;
    Ok(sorted.get(..kept.max(CROP_FLOOR)).unwrap_or(sorted))
}

/// Compares two classes with Welch's t statistic.
fn welch(
    row: Row,
    left: &[u64],
    right: &[u64],
    partials: &mut Vec<f64>,
    next: &mut Vec<f64>,
) -> Result<Outcome, RunError> {
    welch_comparison(row, left, right, partials, next).map(|comparison| comparison.outcome)
}

/// Compares two classes with Welch's t statistic and returns their means with the outcome.
fn welch_comparison(
    row: Row,
    left: &[u64],
    right: &[u64],
    partials: &mut Vec<f64>,
    next: &mut Vec<f64>,
) -> Result<WelchComparison, RunError> {
    let left_moments = moments(row, left, partials, next)?;
    let right_moments = moments(row, right, partials, next)?;
    let standard_error = (left_moments.variance / left_moments.count
        + right_moments.variance / right_moments.count)
        .sqrt();
    if standard_error.is_nan() || standard_error > 0.0_f64 {
        let difference = left_moments.mean - right_moments.mean;
        return Ok(WelchComparison {
            left_mean: left_moments.mean,
            outcome: Outcome::Welch {
                difference,
                standard_error,
                statistic: difference / standard_error,
            },
            right_mean: right_moments.mean,
        });
    }
    let (Some(&first_left), Some(&first_right)) = (left.first(), right.first()) else {
        return Err(RunError::MissingClass { row });
    };
    if left.iter().any(|&value| value != first_left)
        || right.iter().any(|&value| value != first_right)
    {
        return Err(RunError::UnexpectedZeroVariance { row });
    }
    #[expect(
        clippy::arithmetic_side_effects,
        reason = "both operands lie in 0..2^64, so the difference lies in the range of i128"
    )]
    let difference = i128::from(first_left) - i128::from(first_right);
    Ok(WelchComparison {
        left_mean: left_moments.mean,
        outcome: Outcome::Constant { difference },
        right_mean: right_moments.mean,
    })
}

/// The mean and the sample variance of `values`.
fn moments(
    row: Row,
    values: &[u64],
    partials: &mut Vec<f64>,
    next: &mut Vec<f64>,
) -> Result<Moments, RunError> {
    let [_, after_first @ ..] = values else { return Err(RunError::MissingClass { row }) };
    if after_first.is_empty() {
        return Err(RunError::MissingClass { row });
    }
    let mean = mean(row, values, partials, next)?;
    let squares =
        fsum_with(values.iter().map(|&value| squared_deviation(value, mean)), partials, next)?;
    Ok(Moments {
        count: len_to_f64(values.len()),
        mean,
        variance: squares / len_to_f64(after_first.len()),
    })
}

/// The mean of `values`: their exact sum, rounded once, divided by their number.
fn mean(
    row: Row,
    values: &[u64],
    partials: &mut Vec<f64>,
    next: &mut Vec<f64>,
) -> Result<f64, RunError> {
    if values.is_empty() {
        return Err(RunError::MissingClass { row });
    }
    let total =
        fsum_with(values.iter().map(|&value| cast::round_u64_to_f64(value)), partials, next)?;
    Ok(total / len_to_f64(values.len()))
}

/// The square of the distance of `value` from `mean`.
const fn squared_deviation(value: u64, mean: f64) -> f64 {
    let deviation = cast::round_u64_to_f64(value) - mean;
    deviation * deviation
}

/// A length as a float: Python's `float(len(values))`.
const fn len_to_f64(len: usize) -> f64 {
    cast::round_u64_to_f64(cast::widen_usize_to_u64(len))
}

/// The sum of `values`, rounded once from the exact sum: Python's `math.fsum`, reusing
/// `partials` and `next`.
///
/// This is Shewchuk's algorithm with `CPython`'s final correction for rounding half to even across
/// the partial sums (`math_fsum` in `Modules/mathmodule.c`).
pub(crate) fn fsum_with<I: IntoIterator<Item = f64>>(
    values: I,
    partials: &mut Vec<f64>,
    next: &mut Vec<f64>,
) -> Result<f64, RunError> {
    partials.clear();
    next.clear();
    let mut special_sum: Option<f64> = None;
    let mut infinite_sum: f64 = 0.0;
    for value in values {
        let high_part = add_exactly(partials, value, next);
        mem::swap(partials, next);
        if high_part.is_finite() {
            if high_part.abs() > 0.0_f64 {
                partials.push(high_part);
            }
            continue;
        }
        if value.is_finite() {
            return Err(RunError::SumOverflow);
        }
        if value.is_infinite() {
            infinite_sum += value;
        }
        special_sum = Some(special_sum.unwrap_or(0.0_f64) + value);
        partials.clear();
    }
    if let Some(special) = special_sum {
        if infinite_sum.is_nan() {
            return Err(RunError::InvalidSum);
        }
        return Ok(special);
    }
    Ok(round_partials(partials))
}

/// Adds `value` to the exact sum that `partials` holds: writes the nonzero low parts to `next`, in
/// the order of `partials`, and returns the high part that remains.
fn add_exactly(partials: &[f64], value: f64, next: &mut Vec<f64>) -> f64 {
    next.clear();
    let mut high_part = value;
    for &partial in partials {
        let (larger, smaller) = if high_part.abs() < partial.abs() {
            (partial, high_part)
        } else {
            (high_part, partial)
        };
        let high = larger + smaller;
        let low = smaller - (high - larger);
        if low.abs() > 0.0_f64 {
            next.push(low);
        }
        high_part = high;
    }
    high_part
}

/// Rounds the exact sum that `partials` holds, from the largest partial down, to the nearest
/// float, ties to even.
fn round_partials(partials: &mut Vec<f64>) -> f64 {
    let Some(mut high) = partials.pop() else { return 0.0 };
    let mut low: f64 = 0.0;
    // Bound: each pass removes one partial.
    while let Some(next) = partials.pop() {
        let larger = high;
        high = larger + next;
        low = next - (high - larger);
        if low.abs() > 0.0_f64 {
            break;
        }
    }
    let Some(&below) = partials.last() else { return high };
    let both_negative = low < 0.0_f64 && below < 0.0_f64;
    let both_positive = low > 0.0_f64 && below > 0.0_f64;
    if both_negative || both_positive {
        let doubled = low * DOUBLING;
        let rounded = high + doubled;
        if doubled.partial_cmp(&(rounded - high)) == Some(Ordering::Equal) {
            high = rounded;
        }
    }
    high
}

#[cfg(test)]
mod tests {
    use allocators::{AllocationCounts, CountingSystem};

    use super::*;

    /// Python's `math.fsum` of `values`.
    fn fsum<I: IntoIterator<Item = f64>>(values: I) -> Result<f64, RunError> {
        let mut partials = Vec::new();
        let mut next = Vec::new();
        fsum_with(values, &mut partials, &mut next)
    }

    /// Python's `math.fsum` of `values`.
    fn sum(values: &[f64]) -> f64 {
        fsum(values.iter().copied()).unwrap()
    }

    /// Two to the power `exponent`, exactly, from the subnormal range to the largest normal.
    fn power_of_two(exponent: i32) -> f64 {
        if exponent < -1022_i32 {
            let shift = u32::try_from(exponent.checked_add(1074).unwrap()).unwrap();
            return f64::from_bits(1_u64.checked_shl(shift).unwrap());
        }
        let biased = u64::try_from(exponent.checked_add(1023).unwrap()).unwrap();
        f64::from_bits(biased.checked_shl(52).unwrap())
    }

    /// Term `term` of the alternating harmonic series: `(-1) ** term / term`.
    fn alternating(term: i32) -> f64 {
        let sign = if term.checked_rem(2).unwrap() == 0_i32 { 1.0_f64 } else { -1.0_f64 };
        sign / f64::from(term)
    }

    #[test]
    fn fsum_of_nothing_is_zero() {
        assert_eq!(sum(&[]).to_bits(), 0.0_f64.to_bits());
        assert_eq!(sum(&[-0.0_f64]).to_bits(), 0.0_f64.to_bits());
    }

    #[test]
    fn fsum_cancels_large_terms_exactly() {
        let values = [1e100_f64, 1.0_f64, -1e100_f64, 1e-100_f64, 1e50_f64, -1.0_f64, -1e50_f64];
        assert_eq!(sum(&values).to_bits(), 1e-100_f64.to_bits());
    }

    #[test]
    fn fsum_rounds_half_to_even_across_partials() {
        let two_53 = power_of_two(53);
        assert_eq!(sum(&[two_53, -0.5_f64, -power_of_two(-54)]), two_53 - 1.0_f64);
        assert_eq!(sum(&[two_53, 1.0_f64, power_of_two(-100)]), two_53 + 2.0_f64);
        assert_eq!(sum(&[two_53 + 10.0_f64, 1.0_f64, power_of_two(-100)]), two_53 + 12.0_f64);
        assert_eq!(sum(&[two_53 - 4.0_f64, 0.5_f64, power_of_two(-54)]), two_53 - 3.0_f64);
        assert_eq!(
            sum(&[1e16_f64, 1.0_f64, 1e-16_f64]).to_bits(),
            10_000_000_000_000_002.0_f64.to_bits()
        );
        assert_eq!(
            sum(&[1e-16_f64, 1.0_f64, 1e16_f64]).to_bits(),
            10_000_000_000_000_002.0_f64.to_bits()
        );
    }

    #[test]
    fn fsum_cancels_terms_that_differ_in_the_last_bit() {
        let near_one = 1.0_f64 - power_of_two(-53);
        let values = [1e16_f64 - 2.0_f64, near_one, -(1e16_f64 - 2.0_f64), -near_one];
        assert_eq!(sum(&values).to_bits(), 0.0_f64.to_bits());
    }

    #[test]
    fn fsum_of_the_harmonic_series_matches_python() {
        let values: Vec<f64> = (1_i32..=1000_i32).map(|term| 1.0_f64 / f64::from(term)).collect();
        assert_eq!(sum(&values).to_bits(), 0x401D_F11F_45F4_E61A);
    }

    #[test]
    fn fsum_of_the_alternating_harmonic_series_matches_python() {
        let values: Vec<f64> = (1_i32..=1000_i32).map(alternating).collect();
        assert_eq!(sum(&values).to_bits(), 0xBFE6_2A2A_F1BD_3624);
    }

    #[test]
    fn fsum_keeps_more_partials_than_cpython_holds_on_its_stack() {
        let mut values: Vec<f64> = (-1074_i32..972_i32).step_by(2).map(spread).collect();
        values.push(-power_of_two(1022));
        assert_eq!(sum(&values).to_bits(), 0x7C95_5555_5555_5555);
    }

    /// The term of `CPython`'s test of a long list of partials for `exponent`.
    fn spread(exponent: i32) -> f64 {
        let low = power_of_two(exponent);
        let middle = power_of_two(exponent.checked_add(50).unwrap());
        let high = power_of_two(exponent.checked_add(52).unwrap());
        low - middle + high
    }

    #[test]
    fn fsum_reports_an_intermediate_overflow() {
        let result = fsum([1e308_f64, 1e308_f64]);
        assert!(matches!(result, Err(RunError::SumOverflow)));
    }

    #[test]
    fn fsum_rejects_both_infinities() {
        let result = fsum([f64::INFINITY, f64::NEG_INFINITY]);
        assert!(matches!(result, Err(RunError::InvalidSum)));
    }

    #[test]
    fn fsum_returns_an_infinite_term() {
        assert_eq!(sum(&[1.0_f64, f64::INFINITY, 2.0_f64]), f64::INFINITY);
        assert!(sum(&[1.0_f64, f64::NAN]).is_nan());
    }

    #[test]
    fn welch_compares_two_varying_classes() {
        let mut scratch = Scratch::EMPTY;
        let outcome = welch(
            Row::TimingSafeEql,
            &[1, 2, 3],
            &[2, 4],
            &mut scratch.partials,
            &mut scratch.next,
        )
        .unwrap();
        let Outcome::Welch { difference, standard_error, statistic } = outcome else {
            panic!("expected a statistic, found {outcome:?}");
        };
        assert_eq!(difference.to_bits(), (-1.0_f64).to_bits());
        assert_eq!(standard_error.to_bits(), 1.154_700_538_379_251_5_f64.to_bits());
        assert_eq!(statistic.to_bits(), (-0.866_025_403_784_438_7_f64).to_bits());
        assert_eq!(outcome.comparison(), "welch");
    }

    #[test]
    fn welch_reports_the_difference_of_two_constant_classes() {
        let mut scratch = Scratch::EMPTY;
        let outcome = welch(
            Row::TimingSafeEql,
            &[7, 7],
            &[9, 9, 9],
            &mut scratch.partials,
            &mut scratch.next,
        )
        .unwrap();
        assert_eq!(outcome, Outcome::Constant { difference: -2 });
        assert_eq!(outcome.comparison(), "different_constant_samples");
        let equal =
            welch(Row::TimingSafeEql, &[7, 7], &[7, 7], &mut scratch.partials, &mut scratch.next)
                .unwrap();
        assert_eq!(equal.comparison(), "equal_constant_samples");
    }

    #[test]
    fn welch_rejects_zero_variance_of_values_that_differ() {
        let mut scratch = Scratch::EMPTY;
        let large = 1_u64 << 60_i32;
        let result = welch(
            Row::TimingSafeEql,
            &[large, large + 1],
            &[5, 5],
            &mut scratch.partials,
            &mut scratch.next,
        );
        assert!(matches!(
            result,
            Err(RunError::UnexpectedZeroVariance { row: Row::TimingSafeEql })
        ));
    }

    #[test]
    fn welch_rejects_a_class_of_one_observation() {
        let mut scratch = Scratch::EMPTY;
        let result =
            welch(Row::TimingSafeSelect, &[1], &[2, 3], &mut scratch.partials, &mut scratch.next);
        assert!(matches!(result, Err(RunError::MissingClass { row: Row::TimingSafeSelect })));
    }

    #[test]
    fn mean_rejects_an_empty_class() {
        let mut scratch = Scratch::EMPTY;
        let result = mean(Row::TimingSafeSelect, &[], &mut scratch.partials, &mut scratch.next);
        assert!(matches!(result, Err(RunError::MissingClass { row: Row::TimingSafeSelect })));
    }

    #[test]
    fn cropped_keeps_the_fastest_fraction_of_the_sorted_class() {
        let values: Vec<u64> = (0..200).rev().collect();
        let sorted: Vec<u64> = (0..200).collect();
        assert_eq!(cropped(&values, &sorted, Crop::Full).unwrap(), &values[..]);
        assert_eq!(cropped(&values, &sorted, Crop::Upper995).unwrap(), &sorted[..199]);
        assert_eq!(cropped(&values, &sorted, Crop::Upper99).unwrap(), &sorted[..198]);
        assert_eq!(cropped(&values, &sorted, Crop::Upper95).unwrap(), &sorted[..190]);
    }

    #[test]
    fn cropped_keeps_at_least_two_observations() {
        let sorted = [1, 2, 3];
        assert_eq!(cropped(&sorted, &sorted, Crop::Upper95).unwrap(), &sorted[..2]);
    }

    #[test]
    fn row_report_counts_and_averages_each_class() {
        let mut scratch = Scratch::EMPTY;
        let report =
            row_report(Row::PositiveControl, &[1, 2, 3, 4], &[10, 20], &mut scratch).unwrap();
        assert_eq!((report.class_0, report.class_1), (4, 2));
        assert_eq!(report.class_0_mean.to_bits(), 2.5_f64.to_bits());
        assert_eq!(report.class_1_mean.to_bits(), 15.0_f64.to_bits());
        assert_eq!(report.observations, 6);
        assert_eq!(report.threshold(), Threshold::Control);
        assert!(!report.has_signal());
    }

    #[test]
    fn max_abs_welch_is_absent_without_a_statistic() {
        let mut scratch = Scratch::EMPTY;
        let report = row_report(Row::TimingSafeEql, &[3, 3], &[3, 3], &mut scratch).unwrap();
        assert_eq!(report.max_abs_welch(), None);
    }

    #[test]
    fn row_report_and_fsum_reuse_warmed_scratch_without_allocating() {
        let mut scratch = Scratch::EMPTY;
        let class_0 = [100_u64, 102, 101, 104, 103, 99, 105, 100];
        let class_1 = [101_u64, 103, 102, 100, 104, 102, 101, 103];
        let first = row_report(Row::TimingSafeEql, &class_0, &class_1, &mut scratch).unwrap();
        let before = CountingSystem::counts();
        let second = row_report(Row::TimingSafeEql, &class_0, &class_1, &mut scratch).unwrap();
        let summed =
            fsum_with([1e16_f64, 1.0_f64, 1e-16_f64], &mut scratch.partials, &mut scratch.next)
                .unwrap();
        let after = CountingSystem::counts();
        assert_eq!(first.observations, second.observations);
        assert_eq!(summed.to_bits(), 10_000_000_000_000_002.0_f64.to_bits());
        assert_eq!(after.since(before), AllocationCounts::ZERO);
    }
}
