//! The report as Python writes it with `json.dumps(report, sort_keys=True, separators=(",", ":"),
//! allow_nan=False)`: compact, keys in code-point order, and floats in the form of `float.__repr__`.

use std::io::{self, Write as _};

use crate::statistics::{self, Outcome, RowReport, Threshold};
use crate::{RunError, cast};

/// Least decimal exponent `float.__repr__` writes without an exponent.
const MIN_FIXED_EXPONENT: i64 = -4;

/// Greatest decimal exponent `float.__repr__` writes without an exponent.
const MAX_FIXED_EXPONENT: i64 = 15;

/// Bytes that hold the shortest exponent notation of every finite `f64`.
const FLOAT_TEXT_BYTES: usize = 32;

/// Most significant digits of the shortest form of an `f64`.
const MAX_FLOAT_DIGITS: usize = 17;

/// Radix of the exponent.
const DECIMAL_RADIX: u32 = 10;

/// One scalar of the report: a number, `null` or a string.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Scalar {
    /// A Python `float`.
    Float(f64),
    /// A Python `int`.
    Integer(i128),
    /// Python's `None`.
    Null,
    /// A Python `str` that needs no escape.
    Text(&'static str),
}

/// Writes `reports`, which are sorted by the names of their rows, and a line feed to `sink`.
pub(crate) fn write_report<W: io::Write>(
    sink: &mut W,
    reports: &[RowReport],
) -> Result<(), RunError> {
    let mut separator = "{";
    for report in reports {
        write!(sink, "{separator}\"{}\":", report.row).map_err(RunError::Output)?;
        write_row(sink, report)?;
        separator = ",";
    }
    if reports.is_empty() {
        sink.write_all(b"{").map_err(RunError::Output)?;
    }
    sink.write_all(b"}\n").map_err(RunError::Output)
}

/// Writes the object of one row, its keys in code-point order.
fn write_row<W: io::Write>(sink: &mut W, report: &RowReport) -> Result<(), RunError> {
    let threshold = report.threshold();
    let thresholds =
        report.outcomes.each_ref().map(|outcome| threshold_difference(threshold, outcome));
    write_member(sink, "{\"class_0\":", &count(report.class_0))?;
    write_member(sink, ",\"class_0_mean_ns\":", &Scalar::Float(report.class_0_mean))?;
    write_member(sink, ",\"class_1\":", &count(report.class_1))?;
    write_member(sink, ",\"class_1_mean_ns\":", &Scalar::Float(report.class_1_mean))?;
    write_crops(sink, ",\"comparison\":", &report.outcomes.each_ref().map(comparison))?;
    let largest = report.max_abs_welch().map(Scalar::Float).unwrap_or(Scalar::Null);
    write_member(sink, ",\"max_abs_welch\":", &largest)?;
    write_crops(sink, ",\"mean_difference_ns\":", &report.outcomes.each_ref().map(difference))?;
    write_member(sink, ",\"observations\":", &count(report.observations))?;
    write_crops(sink, ",\"standard_error_ns\":", &report.outcomes.each_ref().map(standard_error))?;
    write_crops(sink, ",\"threshold_difference_ns\":", &thresholds)?;
    write_crops(sink, ",\"welch\":", &report.outcomes.each_ref().map(statistic))?;
    sink.write_all(b"}").map_err(RunError::Output)
}

/// Writes `head` and then an object with one member per cut, the value of each the scalar at the
/// same position of `values`.
fn write_crops<W: io::Write>(
    sink: &mut W,
    head: &str,
    values: &[Scalar; statistics::CROP_COUNT],
) -> Result<(), RunError> {
    sink.write_all(head.as_bytes()).map_err(RunError::Output)?;
    let mut separator = "{";
    // reason: both arrays hold CROP_COUNT elements.
    for (crop, value) in statistics::CROPS.iter().zip(values) {
        write!(sink, "{separator}\"{}\":", crop.label()).map_err(RunError::Output)?;
        write_value(sink, value)?;
        separator = ",";
    }
    sink.write_all(b"}").map_err(RunError::Output)
}

/// Writes `head` and then `value`.
fn write_member<W: io::Write>(sink: &mut W, head: &str, value: &Scalar) -> Result<(), RunError> {
    sink.write_all(head.as_bytes()).map_err(RunError::Output)?;
    write_value(sink, value)
}

/// Writes one value as Python's `json` module writes it.
fn write_value<W: io::Write>(sink: &mut W, value: &Scalar) -> Result<(), RunError> {
    match *value {
        Scalar::Float(number) => write_float(sink, number),
        Scalar::Integer(number) => write!(sink, "{number}").map_err(RunError::Output),
        Scalar::Null => sink.write_all(b"null").map_err(RunError::Output),
        Scalar::Text(text) => write!(sink, "\"{text}\"").map_err(RunError::Output),
    }
}

/// A count of observations as a Python `int`.
fn count(observations: usize) -> Scalar {
    Scalar::Integer(i128::from(cast::widen_usize_to_u64(observations)))
}

/// The value of `comparison` for one cut.
const fn comparison(outcome: &Outcome) -> Scalar {
    Scalar::Text(outcome.comparison())
}

/// The value of `mean_difference_ns` for one cut.
const fn difference(outcome: &Outcome) -> Scalar {
    match *outcome {
        Outcome::Constant { difference } => Scalar::Integer(difference),
        Outcome::Welch { difference, standard_error: _, statistic: _ } => Scalar::Float(difference),
    }
}

/// The value of `standard_error_ns` for one cut: Python's integer zero when no statistic exists.
const fn standard_error(outcome: &Outcome) -> Scalar {
    match *outcome {
        Outcome::Constant { difference: _ } => Scalar::Integer(0),
        Outcome::Welch { difference: _, standard_error, statistic: _ } => {
            Scalar::Float(standard_error)
        }
    }
}

/// The value of `welch` for one cut.
const fn statistic(outcome: &Outcome) -> Scalar {
    match *outcome {
        Outcome::Constant { difference: _ } => Scalar::Null,
        Outcome::Welch { difference: _, standard_error: _, statistic } => Scalar::Float(statistic),
    }
}

/// The value of `threshold_difference_ns` for one cut: `threshold`, the threshold of the row, times
/// the standard error.
///
/// Python multiplies its integer zero by the integer 10 of the positive control, which stays an
/// integer, and by the float 4.5 of every other row, which gives a float.
const fn threshold_difference(threshold: Threshold, outcome: &Outcome) -> Scalar {
    match (*outcome, threshold) {
        (Outcome::Constant { difference: _ }, Threshold::Control) => Scalar::Integer(0),
        (Outcome::Constant { difference: _ }, Threshold::Row) => Scalar::Float(0.0),
        (
            Outcome::Welch { difference: _, standard_error, statistic: _ },
            Threshold::Control | Threshold::Row,
        ) => Scalar::Float(threshold.distance() * standard_error),
    }
}

/// The shortest decimal digits of a finite float and the place of its point.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Decimal {
    /// Number of digits in `digits`, at most [`MAX_FLOAT_DIGITS`].
    count: u8,
    /// The significant digits, as ASCII.
    digits: [u8; MAX_FLOAT_DIGITS],
    /// The power of ten of the first digit.
    exponent: i64,
    /// Whether the sign is negative.
    negative: bool,
}

impl Decimal {
    /// Reads the digits from the exponent notation that `core::fmt` writes for `{:e}`.
    fn read(text: &[u8]) -> Self {
        let mut decimal =
            Self { count: 0, digits: [b'0'; MAX_FLOAT_DIGITS], exponent: 0, negative: false };
        let mut in_exponent = false;
        let mut exponent_negative = false;
        for &byte in text {
            let digit = char::from(byte).to_digit(DECIMAL_RADIX);
            match (byte, digit) {
                (b'-', _) if in_exponent => exponent_negative = true,
                (b'-', _) => decimal.negative = true,
                (b'e', _) => in_exponent = true,
                (_, Some(value)) if in_exponent => {
                    decimal.exponent = decimal
                        .exponent
                        .saturating_mul(i64::from(DECIMAL_RADIX))
                        .saturating_add(i64::from(value));
                }
                (_, Some(_)) => decimal.push_digit(byte),
                (_, None) => {}
            }
        }
        if exponent_negative {
            decimal.exponent = decimal.exponent.saturating_neg();
        }
        decimal
    }

    /// Appends one significant digit.
    fn push_digit(&mut self, digit: u8) {
        if let Some(slot) = self.digits.get_mut(usize::from(self.count)) {
            *slot = digit;
            self.count = self.count.saturating_add(1);
        }
    }

    /// Returns the significant digits.
    fn significant(&self) -> impl Iterator<Item = &u8> {
        self.digits.iter().take(usize::from(self.count))
    }
}

/// Writes `value` to `sink` as Python's `float.__repr__` writes it, rejecting non-finite numbers
/// without allocating.
fn write_float<W: io::Write>(sink: &mut W, value: f64) -> Result<(), RunError> {
    if !value.is_finite() {
        return Err(RunError::NonFiniteNumber);
    }
    let mut text = [b' '; FLOAT_TEXT_BYTES];
    let mut free: &mut [u8] = &mut text;
    write!(free, "{value:e}").map_err(RunError::Output)?;
    let decimal = Decimal::read(text.trim_ascii_end());
    if decimal.negative {
        sink.write_all(b"-").map_err(RunError::Output)?;
    }
    if (MIN_FIXED_EXPONENT..=MAX_FIXED_EXPONENT).contains(&decimal.exponent) {
        return write_fixed(sink, &decimal);
    }
    write_scientific(sink, &decimal)
}

/// Writes the digits of `decimal` with a point and without an exponent.
fn write_fixed<W: io::Write>(sink: &mut W, decimal: &Decimal) -> Result<(), RunError> {
    let count = i64::from(decimal.count);
    let point = decimal.exponent.saturating_add(1);
    if point <= 0 {
        sink.write_all(b"0.").map_err(RunError::Output)?;
        for _ in point..0 {
            sink.write_all(b"0").map_err(RunError::Output)?;
        }
        for &digit in decimal.significant() {
            sink.write_all(&[digit]).map_err(RunError::Output)?;
        }
        return Ok(());
    }
    for (place, &digit) in (0_i64..).zip(decimal.significant()) {
        if place == point {
            sink.write_all(b".").map_err(RunError::Output)?;
        }
        sink.write_all(&[digit]).map_err(RunError::Output)?;
    }
    if point < count {
        return Ok(());
    }
    for _ in count..point {
        sink.write_all(b"0").map_err(RunError::Output)?;
    }
    sink.write_all(b".0").map_err(RunError::Output)
}

/// Writes the digits of `decimal` with an exponent of at least two digits.
fn write_scientific<W: io::Write>(sink: &mut W, decimal: &Decimal) -> Result<(), RunError> {
    for (place, &digit) in decimal.significant().enumerate() {
        if place == 1 {
            sink.write_all(b".").map_err(RunError::Output)?;
        }
        sink.write_all(&[digit]).map_err(RunError::Output)?;
    }
    let sign = if decimal.exponent < 0 { '-' } else { '+' };
    write!(sink, "e{sign}{:02}", decimal.exponent.unsigned_abs()).map_err(RunError::Output)
}

#[cfg(test)]
mod tests {
    use allocators::{AllocationCounts, CountingSystem};

    use super::*;
    use crate::row::Row;

    /// Python's `repr` of `value`, or `None` when not finite.
    fn float_repr(value: f64) -> Option<String> {
        let mut sink = Vec::new();
        match write_float(&mut sink, value) {
            Ok(()) => Some(String::from_utf8(sink).unwrap()),
            Err(RunError::NonFiniteNumber) => None,
            Err(failure) => panic!("unexpected float formatting failure: {failure:?}"),
        }
    }

    /// Python's `repr` of `value`.
    fn repr(value: f64) -> String {
        float_repr(value).unwrap()
    }

    /// A report of `row` with the same outcome after every cut.
    fn report(row: Row, outcome: &Outcome) -> RowReport {
        RowReport {
            class_0: 2,
            class_0_mean: 1.5,
            class_1: 3,
            class_1_mean: 12.0,
            observations: 5,
            outcomes: [*outcome; statistics::CROP_COUNT],
            row,
        }
    }

    #[test]
    fn float_repr_matches_python_between_the_exponent_limits() {
        assert_eq!(repr(0.0), "0.0");
        assert_eq!(repr(-0.0), "-0.0");
        assert_eq!(repr(1.0), "1.0");
        assert_eq!(repr(12.0), "12.0");
        assert_eq!(repr(0.1), "0.1");
        assert_eq!(repr(0.3), "0.3");
        assert_eq!(repr(0.0001), "0.0001");
        assert_eq!(repr(4.35), "4.35");
        assert_eq!(repr(100.0), "100.0");
        assert_eq!(repr(2.0 / 3.0), "0.6666666666666666");
        assert_eq!(repr(123_456_789.125), "123456789.125");
        assert_eq!(repr(1e15), "1000000000000000.0");
        assert_eq!(repr(9_999_999_999_999_998.0), "9999999999999998.0");
    }

    #[test]
    fn float_repr_matches_python_beyond_the_exponent_limits() {
        assert_eq!(repr(1e-5), "1e-05");
        assert_eq!(repr(-2.5e-7), "-2.5e-07");
        assert_eq!(repr(1e-4 / 3.0), "3.3333333333333335e-05");
        assert_eq!(repr(1e16), "1e+16");
        assert_eq!(repr(1.5e16), "1.5e+16");
        assert_eq!(repr(1e22), "1e+22");
        assert_eq!(repr(123_456_789_012_345_680.0), "1.2345678901234568e+17");
        assert_eq!(repr(f64::from_bits(1)), "5e-324");
        assert_eq!(repr(f64::from_bits(3)), "1.5e-323");
        assert_eq!(repr(f64::MAX), "1.7976931348623157e+308");
    }

    #[test]
    fn float_repr_rejects_what_is_not_finite() {
        assert_eq!(float_repr(f64::INFINITY), None);
        assert_eq!(float_repr(f64::NAN), None);
    }

    #[test]
    fn write_report_matches_python_for_a_row_with_a_statistic() {
        let outcome =
            Outcome::Welch { difference: -1.0_f64, standard_error: 0.5_f64, statistic: -2.0_f64 };
        let mut sink: Vec<u8> = Vec::new();
        write_report(&mut sink, &[report(Row::TimingSafeEql, &outcome)]).unwrap();
        let expected = concat!(
            r#"{"timing_safe_eql":{"class_0":2,"class_0_mean_ns":1.5,"class_1":3,"class_1_mean_ns":12.0,"#,
            r#""comparison":{"full":"welch","upper_0.95":"welch","upper_0.99":"welch","upper_0.995":"welch"},"#,
            r#""max_abs_welch":2.0,"mean_difference_ns":{"full":-1.0,"upper_0.95":-1.0,"upper_0.99":-1.0,"upper_0.995":-1.0},"#,
            r#""observations":5,"standard_error_ns":{"full":0.5,"upper_0.95":0.5,"upper_0.99":0.5,"upper_0.995":0.5},"#,
            r#""threshold_difference_ns":{"full":2.25,"upper_0.95":2.25,"upper_0.99":2.25,"upper_0.995":2.25},"#,
            r#""welch":{"full":-2.0,"upper_0.95":-2.0,"upper_0.99":-2.0,"upper_0.995":-2.0}}}"#,
            "\n"
        );
        assert_eq!(String::from_utf8(sink).unwrap(), expected);
    }

    #[test]
    fn write_report_matches_python_for_constant_rows() {
        let outcome = Outcome::Constant { difference: -3 };
        let reports =
            [report(Row::PositiveControl, &outcome), report(Row::TimingSafeSelect, &outcome)];
        let mut sink: Vec<u8> = Vec::new();
        write_report(&mut sink, &reports).unwrap();
        let text = String::from_utf8(sink).unwrap();
        assert!(text.contains(
            r#""positive_control":{"class_0":2,"class_0_mean_ns":1.5,"class_1":3,"class_1_mean_ns":12.0,"comparison":{"full":"different_constant_samples","#
        ));
        assert!(text.contains(
            r#""max_abs_welch":null,"mean_difference_ns":{"full":-3,"upper_0.95":-3,"upper_0.99":-3,"upper_0.995":-3}"#
        ));
        assert!(text.contains(
            r#""standard_error_ns":{"full":0,"upper_0.95":0,"upper_0.99":0,"upper_0.995":0}"#
        ));
        assert!(text.contains(r#""threshold_difference_ns":{"full":0,"upper_0.95":0,"#));
        assert!(text.contains(r#""threshold_difference_ns":{"full":0.0,"upper_0.95":0.0,"#));
        assert!(text.ends_with(concat!(
            r#""welch":{"full":null,"upper_0.95":null,"upper_0.99":null,"upper_0.995":null}}}"#,
            "\n"
        )));
    }

    #[test]
    fn write_report_of_no_rows_is_an_empty_object() {
        let mut sink: Vec<u8> = Vec::new();
        write_report(&mut sink, &[]).unwrap();
        assert_eq!(sink, b"{}\n");
    }

    #[test]
    fn write_report_rejects_a_statistic_that_is_not_finite() {
        let outcome = Outcome::Welch {
            difference: 1.0_f64,
            standard_error: 0.0_f64,
            statistic: f64::INFINITY,
        };
        let mut sink: Vec<u8> = Vec::new();
        let result = write_report(&mut sink, &[report(Row::TimingSafeEql, &outcome)]);
        assert!(matches!(result, Err(RunError::NonFiniteNumber)));
    }

    #[test]
    fn writing_report_into_warmed_sink_makes_zero_allocations() {
        let outcome = Outcome::Welch {
            difference: -1.5e-6_f64,
            standard_error: 0.5_f64,
            statistic: 1.5e16_f64,
        };
        let rows = [report(Row::TimingSafeEql, &outcome)];
        let mut sink: Vec<u8> = Vec::new();
        write_report(&mut sink, &rows).unwrap();
        let expected_len = sink.len();
        sink.clear();
        let before = CountingSystem::counts();
        write_report(&mut sink, &rows).unwrap();
        let after = CountingSystem::counts();
        assert_eq!(sink.len(), expected_len);
        assert_eq!(after.since(before), AllocationCounts::ZERO);
    }

    #[test]
    fn write_report_reports_a_sink_that_is_full() {
        let mut storage = [0_u8; 8];
        let mut sink: &mut [u8] = &mut storage;
        let result = write_report(
            &mut sink,
            &[report(Row::TimingSafeEql, &Outcome::Constant { difference: 0 })],
        );
        assert!(matches!(result, Err(RunError::Output(_))));
    }
}
