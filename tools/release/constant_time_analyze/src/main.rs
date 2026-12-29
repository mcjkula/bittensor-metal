//! Compares the two classes of each row of a constant-time timing capture with Welch's t
//! statistic, writes the report, and fails when the positive control shows no difference or a
//! measured row shows one.
//!
//! This is `tools/release/constant_time_analyze.py`, with the same command line, checks, statistics,
//! report and exit codes:
//!
//! ```text
//! constant_time_analyze [--pico2] <prefix>...
//! ```
//!
//! Each prefix names the capture files of one process, `<prefix>-<row>.bin`. A host capture has
//! five processes, a Pico 2 capture three.

#![forbid(unsafe_code)]

use std::env;
use std::ffi::OsString;
use std::fs::File;
use std::io::{self, BufReader, BufWriter, Write};
use std::path::Path;
use std::process::ExitCode;

use crate::capture::{Capture, Classes, Prefix};
use crate::row::{Row, RowSet};
use crate::statistics::RowReport;

mod capture;
mod cast;
mod json;
mod row;
mod statistics;

/// Exit code when the analysis fails or a verdict is negative.
const EXIT_FAILURE: u8 = 1;

/// Exit code when the command line is rejected.
const EXIT_USAGE: u8 = 2;

/// The usage line.
const USAGE: &str = "usage: constant_time_analyze [--pico2] <prefix>...";

/// The option that selects a Pico 2 capture.
const PICO2_OPTION: &str = "--pico2";

/// The argument after which every argument is a prefix.
const END_OF_OPTIONS: &str = "--";

/// Processes of a host capture.
const HOST_PROCESSES: usize = 5;

/// Fewest observations of one row in a host capture, over every process.
const HOST_MINIMUM_OBSERVATIONS: usize = 1_000_000;

/// Fewest observations of each class in the file of one process.
const MINIMUM_CLASS_OBSERVATIONS: usize = 2;

/// Most observations that one capture file may hold.
const MAX_CAPTURE_OBSERVATIONS: usize = 16_777_216;

/// Most entries that the directory of a prefix may hold.
const MAX_DIRECTORY_ENTRIES: usize = 65_536;

/// The device that recorded the capture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// The host, through the timing harness of the build.
    Host,
    /// The Pico 2, through its firmware.
    Pico2,
}

impl Mode {
    /// The number of processes, and so of prefixes, of a capture.
    const fn processes(self) -> usize {
        match self {
            Self::Host => HOST_PROCESSES,
            Self::Pico2 => row::PICO2_PROCESSES,
        }
    }

    /// The fewest observations of `row`, over every process.
    const fn minimum_observations(self, row: Row) -> usize {
        match self {
            Self::Host => HOST_MINIMUM_OBSERVATIONS,
            Self::Pico2 => row.pico2_minimum_observations(),
        }
    }
}

/// What the command line asks for.
#[derive(Debug)]
struct Arguments<'raw> {
    /// The device that recorded the capture.
    mode: Mode,
    /// The process prefixes, in the order given.
    prefixes: Vec<&'raw Path>,
}

impl<'raw> Arguments<'raw> {
    /// Parses the arguments that follow the program name.
    fn parse(raw: &'raw [OsString]) -> Result<Self, ArgumentsError> {
        let mut mode = Mode::Host;
        let mut prefixes = Vec::new();
        let mut options_ended = false;
        let mut next_position: usize = 1;
        // reason: the range is endless, so the arguments end the loop.
        for (position, argument) in (1..).zip(raw) {
            next_position = position;
            let bytes = argument.as_encoded_bytes();
            if options_ended || bytes == b"-" || !bytes.starts_with(b"-") {
                prefixes.push(Path::new(argument));
                continue;
            }
            if argument == END_OF_OPTIONS {
                options_ended = true;
                continue;
            }
            if argument != PICO2_OPTION {
                return Err(ArgumentsError::UnknownOption { position });
            }
            if mode == Mode::Pico2 {
                return Err(ArgumentsError::DuplicateOption { position });
            }
            mode = Mode::Pico2;
        }
        if prefixes.is_empty() {
            return Err(ArgumentsError::MissingArgument { position: next_position });
        }
        Ok(Self { mode, prefixes })
    }
}

/// Reasons a command line is rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ArgumentsError {
    /// `--pico2` is given twice.
    DuplicateOption {
        /// One-based position of the second `--pico2`.
        position: usize,
    },
    /// No prefix is given.
    MissingArgument {
        /// One-based position of the last argument, or 1 when there is none.
        position: usize,
    },
    /// An argument starts with `-` and is not an option of the program.
    UnknownOption {
        /// One-based position of the argument.
        position: usize,
    },
}

/// Reasons the analysis fails.
#[derive(Debug)]
enum RunError {
    /// A capture file holds more observations than the limit.
    CaptureTooLong(Capture),
    /// Two prefixes name the same capture files.
    DuplicatePrefix,
    /// A row has fewer observations over every process than the analysis requires.
    InsufficientObservations {
        /// The row.
        row: Row,
    },
    /// A float lies outside the range of the integer it becomes.
    IntegerOverflow,
    /// The command line is rejected.
    InvalidArguments(ArgumentsError),
    /// An observation has a class byte other than 0 and 1.
    InvalidClass {
        /// The capture of the observation.
        capture: Capture,
        /// The class byte.
        class: u8,
    },
    /// A float that becomes an integer is NaN.
    InvalidFloat,
    /// A sum holds both infinities.
    InvalidSum,
    /// The directory of a prefix cannot be listed.
    List(io::Error),
    /// A capture file ends inside an observation.
    MalformedCapture(Capture),
    /// A class of a row has fewer than two observations.
    MissingClass {
        /// The row.
        row: Row,
    },
    /// The positive control shows no duration difference.
    MissingSignal,
    /// A statistic is infinite or NaN, which JSON cannot hold.
    NonFiniteNumber,
    /// A Pico 2 capture file holds another number of observations than its row records.
    ObservationCountMismatch(Capture),
    /// A capture file cannot be opened.
    Open(io::Error),
    /// The report cannot be written to standard output.
    Output(io::Error),
    /// The number of prefixes is not the number of processes of the capture.
    ProcessCountMismatch {
        /// The processes of the capture.
        expected: usize,
        /// The prefixes given.
        found: usize,
    },
    /// A capture file cannot be read.
    Read(io::Error),
    /// The directory of a prefix cannot be resolved.
    Resolve(io::Error),
    /// A partial sum of finite values overflows.
    SumOverflow,
    /// Measured rows show a duration difference.
    ThresholdExceeded(RowSet),
    /// The directory of a prefix holds more entries than the limit.
    TooManyEntries,
    /// A class has no variance although its observations differ.
    UnexpectedZeroVariance {
        /// The row.
        row: Row,
    },
    /// The directory of a prefix holds a capture file of a row that is not known.
    UnknownRow {
        /// One-based position of the prefix on the command line.
        process: u8,
    },
    /// A prefix ends without a file name.
    UnsupportedPrefix {
        /// One-based position of the prefix on the command line.
        position: usize,
    },
}

fn main() -> ExitCode {
    #[expect(
        clippy::disallowed_methods,
        reason = "main is the composition root: it alone reads the command line"
    )]
    let raw: Vec<OsString> = env::args_os().skip(1).collect();
    #[expect(
        clippy::disallowed_methods,
        reason = "main is the composition root: it alone reads the working directory, against which relative prefixes resolve"
    )]
    let root = env::current_dir();
    #[expect(
        clippy::disallowed_methods,
        reason = "main is the composition root: it alone opens standard output"
    )]
    let mut output = BufWriter::new(io::stdout().lock());
    let result = match root {
        Ok(root) => run(&raw, &root, &mut output),
        Err(failure) => Err(RunError::Resolve(failure)),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            #[expect(
                clippy::disallowed_methods,
                reason = "main is the composition root: it alone opens standard error"
            )]
            let mut diagnostics = io::stderr().lock();
            report(&failure, &mut diagnostics)
        }
    }
}

/// Analyzes the capture that the command line `raw` names, writes the report to `output`, and
/// returns the verdict. A relative prefix is resolved against `root`.
fn run<W: Write>(raw: &[OsString], root: &Path, output: &mut W) -> Result<(), RunError> {
    let arguments = Arguments::parse(raw).map_err(RunError::InvalidArguments)?;
    let prefixes = resolve_prefixes(root, &arguments)?;
    capture::check_rows(&prefixes, MAX_DIRECTORY_ENTRIES)?;
    let mut reports = Vec::new();
    let mut classes = Classes { zero: Vec::new(), one: Vec::new() };
    let mut current = Classes { zero: Vec::new(), one: Vec::new() };
    let mut scratch = statistics::Scratch::EMPTY;
    for row in captured_rows(&prefixes) {
        reports.push(analyze_row(
            row,
            &prefixes,
            arguments.mode,
            &mut classes,
            &mut current,
            &mut scratch,
        )?);
    }
    let verdict = verdict(&reports);
    reports.sort_unstable_by_key(|report| report.row.name());
    let mut encoded = Vec::new();
    json::write_report(&mut encoded, &reports)?;
    publish(&encoded, output)?;
    verdict
}

/// The rows a capture holds, in the order of [`row::ROWS`]: the positive control, and every row
/// whose capture file any process has. Each of them must then exist for every process, so a
/// capture of fewer rows is judged on its own rows and a partial capture still fails.
fn captured_rows(prefixes: &[Prefix]) -> impl Iterator<Item = Row> {
    row::ROWS.into_iter().filter(|&row| is_captured(prefixes, row))
}

/// Whether `row` is the positive control or any process of `prefixes` has its capture file.
fn is_captured(prefixes: &[Prefix], row: Row) -> bool {
    if row == Row::PositiveControl {
        return true;
    }
    for prefix in prefixes {
        if prefix.capture_path(row).is_file() {
            return true;
        }
    }
    false
}

/// Resolves the prefixes of `arguments` against `root`, and checks their number and that they
/// differ.
fn resolve_prefixes(root: &Path, arguments: &Arguments<'_>) -> Result<Vec<Prefix>, RunError> {
    let expected = arguments.mode.processes();
    let found = arguments.prefixes.len();
    if found != expected {
        return Err(RunError::ProcessCountMismatch { expected, found });
    }
    let mut prefixes: Vec<Prefix> = Vec::new();
    // reason: the range is endless, so the prefixes end the loop.
    for (position, path) in (1..).zip(&arguments.prefixes) {
        let prefix = Prefix::resolve(root, path, position)?;
        if prefixes.contains(&prefix) {
            return Err(RunError::DuplicatePrefix);
        }
        prefixes.push(prefix);
    }
    Ok(prefixes)
}

/// Reads the captures of `row` from every process and computes its statistics, reusing
/// `classes`, `current`, and `scratch`.
fn analyze_row(
    row: Row,
    prefixes: &[Prefix],
    mode: Mode,
    classes: &mut Classes,
    current: &mut Classes,
    scratch: &mut statistics::Scratch,
) -> Result<RowReport, RunError> {
    classes.zero.clear();
    classes.one.clear();
    // reason: the number of prefixes is the number of processes, at most five, far below the 255
    // positions of the range.
    for (process, prefix) in (1..=u8::MAX).zip(prefixes) {
        let capture = Capture { process, row };
        let file = File::open(prefix.capture_path(row)).map_err(RunError::Open)?;
        current.zero.clear();
        current.one.clear();
        capture::read(&mut BufReader::new(file), capture, MAX_CAPTURE_OBSERVATIONS, current)?;
        check_capture(current, capture, mode)?;
        classes.zero.extend_from_slice(&current.zero);
        classes.one.extend_from_slice(&current.one);
    }
    check_observations(row, mode, statistics::observations(&classes.zero, &classes.one))?;
    statistics::row_report(row, &classes.zero, &classes.one, scratch)
}

/// Checks that `row` has at least as many observations over every process as `mode` requires.
const fn check_observations(row: Row, mode: Mode, observations: usize) -> Result<(), RunError> {
    if observations < mode.minimum_observations(row) {
        return Err(RunError::InsufficientObservations { row });
    }
    Ok(())
}

/// Checks the observations of one capture file: two of each class at least, and on the Pico 2
/// exactly the number its row records.
fn check_capture(current: &Classes, capture: Capture, mode: Mode) -> Result<(), RunError> {
    let fewest = current.zero.len().min(current.one.len());
    if fewest < MINIMUM_CLASS_OBSERVATIONS {
        return Err(RunError::MissingClass { row: capture.row });
    }
    let total = statistics::observations(&current.zero, &current.one);
    if mode == Mode::Pico2 && total != capture.row.pico2_observations() {
        return Err(RunError::ObservationCountMismatch(capture));
    }
    Ok(())
}

/// The verdict on `reports`: the positive control shows a duration difference, and no other row
/// does.
fn verdict(reports: &[RowReport]) -> Result<(), RunError> {
    let mut detected = false;
    let mut failures = RowSet::EMPTY;
    for report in reports {
        if report.row == Row::PositiveControl {
            detected = report.has_signal();
        } else if report.has_signal() {
            failures.insert(report.row);
        }
    }
    if !detected {
        return Err(RunError::MissingSignal);
    }
    if !failures.is_empty() {
        return Err(RunError::ThresholdExceeded(failures));
    }
    Ok(())
}

/// Writes the encoded report to `output` and flushes it.
fn publish<W: Write>(encoded: &[u8], output: &mut W) -> Result<(), RunError> {
    output.write_all(encoded).map_err(RunError::Output)?;
    output.flush().map_err(RunError::Output)
}

/// Describes `failure` on `diagnostics` and returns the exit code for it.
#[expect(clippy::too_many_lines, reason = "one match describes every RunError variant")]
fn report<W: Write>(failure: &RunError, diagnostics: &mut W) -> ExitCode {
    match failure {
        RunError::CaptureTooLong(capture) => describe(
            format_args!("{capture} holds more than {MAX_CAPTURE_OBSERVATIONS} observations"),
            EXIT_FAILURE,
            diagnostics,
        ),
        RunError::DuplicatePrefix => {
            describe(format_args!("process prefixes must be distinct"), EXIT_USAGE, diagnostics)
        }
        RunError::InsufficientObservations { row } => {
            describe(format_args!("{row}: too few observations"), EXIT_FAILURE, diagnostics)
        }
        RunError::IntegerOverflow => describe(
            format_args!("a float lies outside the range of its integer"),
            EXIT_FAILURE,
            diagnostics,
        ),
        RunError::InvalidArguments(ArgumentsError::DuplicateOption { position }) => describe(
            format_args!("{USAGE}: argument {position} repeats {PICO2_OPTION}"),
            EXIT_USAGE,
            diagnostics,
        ),
        RunError::InvalidArguments(ArgumentsError::MissingArgument { position }) => describe(
            format_args!("{USAGE}: argument {position}: a prefix is required"),
            EXIT_USAGE,
            diagnostics,
        ),
        RunError::InvalidArguments(ArgumentsError::UnknownOption { position }) => describe(
            format_args!("{USAGE}: argument {position} is not an option"),
            EXIT_USAGE,
            diagnostics,
        ),
        RunError::InvalidClass { capture, class } => {
            describe(format_args!("{capture}: invalid class {class}"), EXIT_FAILURE, diagnostics)
        }
        RunError::InvalidFloat => describe(
            format_args!("a float that becomes an integer is NaN"),
            EXIT_FAILURE,
            diagnostics,
        ),
        RunError::InvalidSum => {
            describe(format_args!("-inf + inf in fsum"), EXIT_FAILURE, diagnostics)
        }
        RunError::List(source) => describe(
            format_args!("cannot list the directory of a prefix: {source}"),
            EXIT_FAILURE,
            diagnostics,
        ),
        RunError::MalformedCapture(capture) => {
            describe(format_args!("{capture}: truncated sample"), EXIT_FAILURE, diagnostics)
        }
        RunError::MissingClass { row } => {
            describe(format_args!("{row}: both classes are required"), EXIT_FAILURE, diagnostics)
        }
        RunError::MissingSignal => describe(
            format_args!("positive control did not detect a difference"),
            EXIT_FAILURE,
            diagnostics,
        ),
        RunError::NonFiniteNumber => {
            describe(format_args!("a statistic is not finite"), EXIT_FAILURE, diagnostics)
        }
        RunError::ObservationCountMismatch(capture) => {
            let required = capture.row.pico2_observations();
            describe(
                format_args!("{capture}: exactly {required} observations required"),
                EXIT_FAILURE,
                diagnostics,
            )
        }
        RunError::Open(source) => describe(
            format_args!("cannot open a capture file: {source}"),
            EXIT_FAILURE,
            diagnostics,
        ),
        RunError::Output(source) => describe(
            format_args!("cannot write to standard output: {source}"),
            EXIT_FAILURE,
            diagnostics,
        ),
        RunError::ProcessCountMismatch { expected, found } => describe(
            format_args!("exactly {expected} process prefixes are required, found {found}"),
            EXIT_USAGE,
            diagnostics,
        ),
        RunError::Read(source) => describe(
            format_args!("cannot read a capture file: {source}"),
            EXIT_FAILURE,
            diagnostics,
        ),
        RunError::Resolve(source) => describe(
            format_args!("cannot resolve the directory of a prefix: {source}"),
            EXIT_FAILURE,
            diagnostics,
        ),
        RunError::SumOverflow => {
            describe(format_args!("intermediate overflow in fsum"), EXIT_FAILURE, diagnostics)
        }
        RunError::ThresholdExceeded(rows) => describe(
            format_args!("constant-time threshold exceeded: {rows}"),
            EXIT_FAILURE,
            diagnostics,
        ),
        RunError::TooManyEntries => describe(
            format_args!("a directory holds over {MAX_DIRECTORY_ENTRIES} entries"),
            EXIT_FAILURE,
            diagnostics,
        ),
        RunError::UnexpectedZeroVariance { row } => describe(
            format_args!("{row}: zero estimated variance for nonconstant measurements"),
            EXIT_FAILURE,
            diagnostics,
        ),
        RunError::UnknownRow { process } => describe(
            format_args!("the directory of prefix {process} holds an unrecognized timing row"),
            EXIT_FAILURE,
            diagnostics,
        ),
        RunError::UnsupportedPrefix { position } => describe(
            format_args!("prefix {position} does not end in a file name"),
            EXIT_FAILURE,
            diagnostics,
        ),
    }
}

/// Writes a diagnostic and returns its exit code.
fn describe<W: Write>(
    message: core::fmt::Arguments<'_>,
    code: u8,
    diagnostics: &mut W,
) -> ExitCode {
    // reason: standard error is the last channel; a failed write has nowhere to be reported.
    writeln!(diagnostics, "constant_time_analyze: {message}").unwrap_or(());
    ExitCode::from(code)
}

#[cfg(test)]
mod tests {
    use allocators::CountingSystem;

    use super::*;
    use crate::statistics::Outcome;

    /// The command line `arguments` as the process receives it.
    fn command_line(arguments: &[&str]) -> Vec<OsString> {
        arguments.iter().map(OsString::from).collect()
    }

    /// The failure of the program on `arguments` with relative prefixes resolved against `/`.
    fn run_failure(arguments: &[&str]) -> RunError {
        let mut output: Vec<u8> = Vec::new();
        run(&command_line(arguments), Path::new("/"), &mut output).unwrap_err()
    }

    /// A report of `row` whose cuts all compare constant classes that differ by `difference`.
    fn constant(row: Row, difference: i128) -> RowReport {
        RowReport {
            class_0: 2,
            class_0_mean: 1.0,
            class_1: 2,
            class_1_mean: 1.0,
            observations: 4,
            outcomes: [Outcome::Constant { difference }; statistics::CROP_COUNT],
            row,
        }
    }

    /// One report per row, in the order of ROWS, with the difference of `difference` for each.
    fn reports<F: Fn(Row) -> i128>(difference: F) -> Vec<RowReport> {
        row::ROWS.iter().map(|&row| constant(row, difference(row))).collect()
    }

    #[test]
    fn parse_reads_the_mode_and_the_prefixes() {
        let raw = command_line(&["a", "--pico2", "b", "--", "--c", "-"]);
        let arguments = Arguments::parse(&raw).unwrap();
        assert_eq!(arguments.mode, Mode::Pico2);
        let prefixes = Vec::from(arguments.prefixes.as_slice());
        assert_eq!(prefixes, [Path::new("a"), Path::new("b"), Path::new("--c"), Path::new("-")]);
    }

    #[test]
    fn parse_rejects_pico2_given_twice() {
        let raw = command_line(&["--pico2", "a", "--pico2"]);
        let failure = Arguments::parse(&raw).unwrap_err();
        assert_eq!(failure, ArgumentsError::DuplicateOption { position: 3 });
    }

    #[test]
    fn parse_rejects_an_unknown_option() {
        let raw = command_line(&["a", "--host"]);
        let failure = Arguments::parse(&raw).unwrap_err();
        assert_eq!(failure, ArgumentsError::UnknownOption { position: 2 });
    }

    #[test]
    fn parse_requires_a_prefix() {
        let raw = command_line(&["--pico2"]);
        let failure = Arguments::parse(&raw).unwrap_err();
        assert_eq!(failure, ArgumentsError::MissingArgument { position: 1 });
    }

    #[test]
    fn run_rejects_an_invalid_command_line() {
        let failure = run_failure(&[]);
        assert!(matches!(
            failure,
            RunError::InvalidArguments(ArgumentsError::MissingArgument { position: 1 })
        ));
    }

    #[test]
    fn run_requires_five_prefixes_for_a_host_capture() {
        let failure = run_failure(&["a", "b", "c", "d"]);
        assert!(matches!(failure, RunError::ProcessCountMismatch { expected: 5, found: 4 }));
    }

    #[test]
    fn run_requires_three_prefixes_for_a_pico2_capture() {
        let failure = run_failure(&["--pico2", "a", "b", "c", "d", "e"]);
        assert!(matches!(failure, RunError::ProcessCountMismatch { expected: 3, found: 5 }));
    }

    #[test]
    fn run_rejects_two_prefixes_that_name_the_same_files() {
        let failure = run_failure(&["a", "b", "./a", "c", "d"]);
        assert!(matches!(failure, RunError::DuplicatePrefix));
    }

    #[test]
    fn run_reports_a_prefix_directory_that_does_not_exist() {
        let failure = run_failure(&["a", "b", "nonexistent/c", "d", "e"]);
        assert!(matches!(failure, RunError::Resolve(_)));
    }

    #[test]
    fn run_rejects_a_prefix_without_a_file_name() {
        let failure = run_failure(&["a", "b", "c", "..", "e"]);
        assert!(matches!(failure, RunError::UnsupportedPrefix { position: 4 }));
    }

    #[test]
    fn analyze_row_reports_a_capture_file_that_cannot_be_opened() {
        let prefix = Prefix::resolve(Path::new("/"), Path::new("nonexistent-prefix"), 1).unwrap();
        let mut classes = Classes { zero: Vec::new(), one: Vec::new() };
        let mut current = Classes { zero: Vec::new(), one: Vec::new() };
        let mut scratch = statistics::Scratch::EMPTY;
        let result = analyze_row(
            Row::TimingSafeEql,
            &[prefix],
            Mode::Host,
            &mut classes,
            &mut current,
            &mut scratch,
        );
        assert!(matches!(result, Err(RunError::Open(_))));
    }

    #[test]
    fn check_capture_requires_two_observations_of_each_class() {
        let capture = Capture { process: 1, row: Row::TimingSafeEql };
        let mut current = Classes { zero: Vec::new(), one: Vec::new() };
        current.zero.extend([1, 2, 3]);
        current.one.extend([4]);
        let result = check_capture(&current, capture, Mode::Host);
        assert!(matches!(result, Err(RunError::MissingClass { row: Row::TimingSafeEql })));
        current.one.extend([5]);
        assert!(matches!(check_capture(&current, capture, Mode::Host), Ok(())));
    }

    #[test]
    fn check_capture_requires_the_pico2_count_of_the_row() {
        let capture = Capture { process: 3, row: Row::PositiveControl };
        let mut current = Classes { zero: Vec::new(), one: Vec::new() };
        current.zero.extend([1; 128]);
        current.one.extend([2; 127]);
        let result = check_capture(&current, capture, Mode::Pico2);
        assert!(
            matches!(result, Err(RunError::ObservationCountMismatch(found)) if found == capture)
        );
        current.one.extend([2]);
        assert!(matches!(check_capture(&current, capture, Mode::Pico2), Ok(())));
    }

    #[test]
    fn check_observations_accepts_the_minimum() {
        let result = check_observations(Row::MlKem768Decaps, Mode::Pico2, 24_576);
        assert!(matches!(result, Ok(())));
        assert!(matches!(check_observations(Row::TimingSafeEql, Mode::Host, 1_000_000), Ok(())));
    }

    #[test]
    fn check_observations_rejects_one_observation_fewer_than_the_minimum() {
        let result = check_observations(Row::MlKem768Decaps, Mode::Pico2, 24_575);
        assert!(matches!(
            result,
            Err(RunError::InsufficientObservations { row: Row::MlKem768Decaps })
        ));
        let host = check_observations(Row::TimingSafeEql, Mode::Host, 999_999);
        assert!(matches!(
            host,
            Err(RunError::InsufficientObservations { row: Row::TimingSafeEql })
        ));
    }

    #[test]
    fn verdict_accepts_a_detected_control_and_quiet_rows() {
        let reports = reports(|row| i128::from(row == Row::PositiveControl));
        assert!(matches!(verdict(&reports), Ok(())));
    }

    #[test]
    fn verdict_rejects_a_control_without_a_difference() {
        let reports = reports(|_| 0);
        assert!(matches!(verdict(&reports), Err(RunError::MissingSignal)));
    }

    #[test]
    fn verdict_lists_every_row_with_a_difference() {
        let loud = [Row::PositiveControl, Row::TimingSafeSelect, Row::TimelockPairSecret];
        let reports = reports(|row| i128::from(loud.contains(&row)));
        let failure = verdict(&reports).unwrap_err();
        let RunError::ThresholdExceeded(rows) = failure else {
            panic!("expected the rows over the threshold, found {failure:?}");
        };
        assert_eq!(format!("{rows}"), "timing_safe_select, timelock_pair_secret");
    }

    #[test]
    fn verdict_matches_row_names_for_subset_and_reordered_captures() {
        let subset = [constant(Row::PositiveControl, 1), constant(Row::MlKem768Decaps, 1)];
        let failure = verdict(&subset).unwrap_err();
        let RunError::ThresholdExceeded(rows) = failure else {
            panic!("expected the rows over the threshold, found {failure:?}");
        };
        assert_eq!(format!("{rows}"), "ml_kem_768_decaps");

        let reordered = [
            constant(Row::TimelockPairSecret, 1),
            constant(Row::PositiveControl, 1),
            constant(Row::MlKem768Decaps, 1),
        ];
        let reordered_failure = verdict(&reordered).unwrap_err();
        let RunError::ThresholdExceeded(reordered_rows) = reordered_failure else {
            panic!("expected the rows over the threshold, found {reordered_failure:?}");
        };
        assert_eq!(format!("{reordered_rows}"), "ml_kem_768_decaps, timelock_pair_secret");
    }

    #[test]
    fn publish_reports_output_that_cannot_be_written() {
        let mut storage = [0_u8; 4];
        let mut output: &mut [u8] = &mut storage;
        let result = publish(b"{}\n...", &mut output);
        assert!(matches!(result, Err(RunError::Output(_))));
    }

    #[test]
    fn report_returns_the_usage_code_for_a_rejected_command_line() {
        let mut diagnostics: Vec<u8> = Vec::new();
        let code = report(&RunError::DuplicatePrefix, &mut diagnostics);
        assert_eq!(code, ExitCode::from(EXIT_USAGE));
        assert_eq!(diagnostics, b"constant_time_analyze: process prefixes must be distinct\n");
    }

    #[test]
    fn report_returns_the_failure_code_for_a_negative_verdict() {
        let mut diagnostics: Vec<u8> = Vec::new();
        let code = report(&RunError::MissingSignal, &mut diagnostics);
        assert_eq!(code, ExitCode::from(EXIT_FAILURE));
    }

    #[global_allocator]
    static HEAP: CountingSystem = CountingSystem;
}
