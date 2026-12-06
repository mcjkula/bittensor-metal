//! Measures the programs of `constant_time` on this machine and writes the
//! samples of each row to a file.
//!
//! The command line is `<prefix> <samples> <seed>`: the samples per row,
//! in decimal, and the seed of the class sequence, in decimal or in
//! hexadecimal after `0x`. The samples of a row go to
//! `<prefix>-<row>.bin` as records of nine bytes: the class, then the
//! duration in nanoseconds as a little-endian `u64`. The last line on
//! standard output names the prefix, the sample count and the seed.

#![forbid(unsafe_code)]

use core::alloc::Allocator;
use core::num::NonZero;
use core::time::Duration;
use std::alloc::System;
use std::backtrace::Backtrace;
use std::env;
use std::ffi::{OsStr, OsString};
use std::fs::OpenOptions;
use std::io::{self, BufWriter, Write};
use std::panic::{self, PanicHookInfo};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

use constant_time::{Benchmark, Row, Xoshiro256};

/// Exit code when the measurement or its output fails.
const EXIT_FAILURE: u8 = 1;

/// Exit code when the command line is rejected.
const EXIT_USAGE: u8 = 2;

/// Prefix of a seed written in hexadecimal.
const HEX_PREFIX: &str = "0x";

/// Radix of a seed written after [`HEX_PREFIX`].
const HEX_RADIX: u32 = 16;

/// End of the name of a file of samples.
const ROW_FILE_SUFFIX: &str = ".bin";

/// Text between the prefix and the row in the name of a file of samples.
const ROW_SEPARATOR: &str = "-";

/// Position of the sample count on the command line.
const SAMPLES_POSITION: usize = 2;

/// Position of the seed on the command line.
const SEED_POSITION: usize = 3;

/// The usage line, printed with a rejected command line.
const USAGE: &str = "usage: constant_time_host <prefix> <samples> <seed>";

/// Bytes of the buffer of each file of samples.
const WRITE_BUFFER_LEN: usize = 64 * 1024;

/// What the command line asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Arguments {
    /// Start of the path of every file of samples.
    prefix: PathBuf,
    /// Samples per row.
    sample_count: NonZero<usize>,
    /// Seed of the classes and of the random inputs.
    seed: u64,
}

/// Reasons a command line is rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ArgumentsError {
    /// The number of arguments is not three.
    CountMismatch {
        /// Number of arguments given.
        count: usize,
    },
    /// An argument is not Unicode text.
    InvalidEncoding {
        /// One-based position of the argument.
        position: usize,
    },
    /// An argument is not a number in the range of its field.
    InvalidNumber {
        /// One-based position of the argument.
        position: usize,
    },
}

/// Reasons the program fails.
#[derive(Debug)]
enum RunError {
    /// A file of samples cannot be created.
    Create(io::Error),
    /// The command line is rejected.
    InvalidArguments(ArgumentsError),
    /// The clock went backwards, or a duration does not fit in 64 bits of
    /// nanoseconds.
    InvalidClockSample,
    /// The allocator refused memory for the samples.
    OutOfMemory,
    /// Standard output cannot be written.
    Output(io::Error),
    /// A file of samples cannot be written.
    Write(io::Error),
}

/// The samples of each row, in memory from one allocator.
type RowSamples<'allocator> =
    Vec<Vec<Sample, &'allocator dyn Allocator>, &'allocator dyn Allocator>;

/// One measurement of a row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Sample {
    /// The class of the input, 0 or 1.
    class: u8,
    /// Duration of the run.
    nanoseconds: u64,
}

impl Arguments {
    /// Parses the arguments that follow the program name.
    fn parse(raw: &[OsString]) -> Result<Self, ArgumentsError> {
        let count = raw.len();
        let [prefix, samples, seed] = raw else {
            return Err(ArgumentsError::CountMismatch { count });
        };
        let Ok(sample_count) = text(samples, SAMPLES_POSITION)?.parse() else {
            return Err(ArgumentsError::InvalidNumber { position: SAMPLES_POSITION });
        };
        let seed_text = text(seed, SEED_POSITION)?;
        let parsed = match seed_text.strip_prefix(HEX_PREFIX) {
            Some(digits) => u64::from_str_radix(digits, HEX_RADIX),
            None => seed_text.parse(),
        };
        let Ok(seed_value) = parsed else {
            return Err(ArgumentsError::InvalidNumber { position: SEED_POSITION });
        };
        Ok(Self { prefix: PathBuf::from(prefix), sample_count, seed: seed_value })
    }
}

fn main() -> ExitCode {
    #[expect(
        clippy::disallowed_methods,
        reason = "main is the composition root: it alone sets the crash report"
    )]
    panic::set_hook(Box::new(crash_report));
    #[expect(
        clippy::disallowed_methods,
        reason = "main is the composition root: it alone reads the command line"
    )]
    let raw: Vec<OsString> = env::args_os().skip(1).collect();
    #[expect(
        clippy::disallowed_methods,
        reason = "main is the composition root: it alone opens standard output"
    )]
    let mut output = BufWriter::new(io::stdout().lock());
    #[expect(
        clippy::disallowed_methods,
        reason = "main is the composition root: it alone reads the clock"
    )]
    let clock: fn() -> Instant = Instant::now;
    match run(&raw, clock, &System, &mut output) {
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

/// Measures every row, writes the file of samples of each, and writes the
/// summary line to `output`.
fn run<W: Write>(
    raw: &[OsString],
    clock: fn() -> Instant,
    allocator: &dyn Allocator,
    output: &mut W,
) -> Result<(), RunError> {
    let arguments = Arguments::parse(raw).map_err(RunError::InvalidArguments)?;
    let rows = collect(&arguments, clock, allocator)?;
    // reason: `collect` returns the samples of each row of `constant_time::ROWS`, in its order.
    for (&row, samples) in constant_time::ROWS.iter().zip(&rows) {
        let file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(row_path(&arguments.prefix, row))
            .map_err(RunError::Create)?;
        let mut writer = BufWriter::with_capacity(WRITE_BUFFER_LEN, file);
        write_samples(samples, &mut writer)?;
    }
    summarize(&arguments, output)
}

/// Describes `failure` on `diagnostics` and returns the exit code for it.
fn report<W: Write>(failure: &RunError, diagnostics: &mut W) -> ExitCode {
    let (written, code) = match failure {
        RunError::InvalidArguments(ArgumentsError::CountMismatch { count }) => (
            writeln!(
                diagnostics,
                "constant_time_host: {USAGE}: expected 3 arguments, found {count}"
            ),
            EXIT_USAGE,
        ),
        RunError::InvalidArguments(ArgumentsError::InvalidEncoding { position }) => (
            writeln!(
                diagnostics,
                "constant_time_host: {USAGE}: argument {position} is not Unicode text"
            ),
            EXIT_USAGE,
        ),
        RunError::InvalidArguments(ArgumentsError::InvalidNumber { position }) => (
            writeln!(
                diagnostics,
                "constant_time_host: {USAGE}: argument {position} is not a number in range"
            ),
            EXIT_USAGE,
        ),
        RunError::Create(source) => (
            writeln!(diagnostics, "constant_time_host: cannot create a file of samples: {source}"),
            EXIT_FAILURE,
        ),
        RunError::InvalidClockSample => (
            writeln!(diagnostics, "constant_time_host: the clock gave a duration out of range"),
            EXIT_FAILURE,
        ),
        RunError::OutOfMemory => (
            writeln!(diagnostics, "constant_time_host: not enough memory for the samples"),
            EXIT_FAILURE,
        ),
        RunError::Output(source) => (
            writeln!(diagnostics, "constant_time_host: cannot write to standard output: {source}"),
            EXIT_FAILURE,
        ),
        RunError::Write(source) => (
            writeln!(diagnostics, "constant_time_host: cannot write a file of samples: {source}"),
            EXIT_FAILURE,
        ),
    };
    // reason: standard error is the last channel; a failed write has nowhere to be reported.
    written.unwrap_or(());
    ExitCode::from(code)
}

/// Draws the classes and inputs from the seed and measures `sample_count`
/// runs of each row, in memory from `allocator`.
///
/// Returns the samples of each row of `constant_time::ROWS`, in its order.
fn collect<'allocator>(
    arguments: &Arguments,
    clock: fn() -> Instant,
    allocator: &'allocator dyn Allocator,
) -> Result<RowSamples<'allocator>, RunError> {
    let mut rows = Vec::new_in(allocator);
    let Ok(()) = rows.try_reserve_exact(constant_time::ROWS.len()) else {
        return Err(RunError::OutOfMemory);
    };
    let mut generator = Xoshiro256::new(arguments.seed);
    let mut benchmark = Benchmark::EMPTY;
    for &row in constant_time::ROWS {
        let mut samples = Vec::new_in(allocator);
        let Ok(()) = samples.try_reserve_exact(arguments.sample_count.get()) else {
            return Err(RunError::OutOfMemory);
        };
        for _ in 0..arguments.sample_count.get() {
            let class = generator.draw_class();
            benchmark.prepare(row, class, &mut generator);
            let start = clock();
            benchmark.run(row, class);
            let end = clock();
            let Some(elapsed) = end.checked_duration_since(start) else {
                return Err(RunError::InvalidClockSample);
            };
            let sample = Sample { class: class.get(), nanoseconds: nanoseconds(elapsed)? };
            if samples.len() < samples.capacity() {
                samples.push(sample);
            }
        }
        if rows.len() < rows.capacity() {
            rows.push(samples);
        }
    }
    Ok(rows)
}

/// Writes the message and the place of a crash, and the calls that led to
/// it, to standard error.
fn crash_report(crash: &PanicHookInfo<'_>) {
    let trace = Backtrace::force_capture();
    #[expect(
        clippy::disallowed_methods,
        reason = "a panic hook has no caller to hand it a stream, so it opens standard error itself"
    )]
    let mut diagnostics = io::stderr().lock();
    // reason: the process aborts after this line, and standard error is the last channel.
    writeln!(diagnostics, "crash: {crash}\n{trace}").unwrap_or(());
}

/// Returns `elapsed` in nanoseconds, or `InvalidClockSample` when it does
/// not fit in 64 bits.
fn nanoseconds(elapsed: Duration) -> Result<u64, RunError> {
    let Ok(nanoseconds) = u64::try_from(elapsed.as_nanos()) else {
        return Err(RunError::InvalidClockSample);
    };
    Ok(nanoseconds)
}

/// Returns the path of the file of samples of `row`: `<prefix>-<row>.bin`.
fn row_path(prefix: &Path, row: Row) -> PathBuf {
    let mut name = prefix.as_os_str().to_os_string();
    name.push(ROW_SEPARATOR);
    name.push(row.name());
    name.push(ROW_FILE_SUFFIX);
    PathBuf::from(name)
}

/// Writes the summary line of a run to `output` and flushes it.
fn summarize<W: Write>(arguments: &Arguments, output: &mut W) -> Result<(), RunError> {
    writeln!(
        output,
        "constant_time_samples prefix={} samples={} seed=0x{:x}",
        arguments.prefix.display(),
        arguments.sample_count,
        arguments.seed,
    )
    .map_err(RunError::Output)?;
    output.flush().map_err(RunError::Output)?;
    Ok(())
}

/// Returns the argument at `position` as text.
fn text(raw: &OsStr, position: usize) -> Result<&str, ArgumentsError> {
    let Some(text) = raw.to_str() else { return Err(ArgumentsError::InvalidEncoding { position }) };
    Ok(text)
}

/// Writes `samples` to `writer` as records of nine bytes, the class and then
/// the nanoseconds as a little-endian `u64`, and flushes it.
fn write_samples<W: Write>(samples: &[Sample], writer: &mut W) -> Result<(), RunError> {
    for sample in samples {
        let [b0, b1, b2, b3, b4, b5, b6, b7] = sample.nanoseconds.to_le_bytes();
        let record = [sample.class, b0, b1, b2, b3, b4, b5, b6, b7];
        writer.write_all(&record).map_err(RunError::Write)?;
    }
    writer.flush().map_err(RunError::Write)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use core::assert_matches;
    use std::os::unix::ffi::OsStringExt as _;

    use allocators::{AllocationCounts, Counting, CountingSystem};

    use super::*;

    /// A clock for runs that must fail before the first measurement.
    fn unread_clock() -> Instant {
        panic!("the clock is read only after the command line and the memory are accepted");
    }

    /// Returns the command line `raw`, one argument per element.
    fn command_line(raw: &[&str]) -> Vec<OsString> {
        raw.iter().map(OsString::from).collect()
    }

    #[test]
    fn parse_reads_a_decimal_seed() {
        let parsed = Arguments::parse(&command_line(&["out/run", "16", "42"]));
        let expected = Arguments {
            prefix: PathBuf::from("out/run"),
            sample_count: NonZero::new(16).unwrap(),
            seed: 42,
        };
        assert_eq!(parsed, Ok(expected));
    }

    #[test]
    fn parse_reads_a_hexadecimal_seed() {
        let parsed = Arguments::parse(&command_line(&["run", "1", "0xDEADBEEF"])).unwrap();
        assert_eq!(parsed.seed, 0xDEAD_BEEF);
    }

    #[test]
    fn parse_rejects_a_wrong_argument_count() {
        for raw in [&["run", "16"][..], &["run", "16", "1", "2"][..]] {
            let parsed = Arguments::parse(&command_line(raw));
            let count = raw.len();
            assert_eq!(parsed, Err(ArgumentsError::CountMismatch { count }), "{raw:?}");
        }
    }

    #[test]
    fn parse_rejects_a_zero_sample_count() {
        let parsed = Arguments::parse(&command_line(&["run", "0", "1"]));
        assert_eq!(parsed, Err(ArgumentsError::InvalidNumber { position: SAMPLES_POSITION }));
    }

    #[test]
    fn parse_rejects_a_seed_out_of_range() {
        for seed in ["18446744073709551616", "0x1_0000_0000_0000_0000", "0x", "seed"] {
            let parsed = Arguments::parse(&command_line(&["run", "1", seed]));
            let expected = Err(ArgumentsError::InvalidNumber { position: SEED_POSITION });
            assert_eq!(parsed, expected, "seed {seed}");
        }
    }

    #[test]
    fn parse_rejects_an_argument_that_is_not_unicode() {
        let raw = [OsString::from("run"), OsString::from_vec(vec![0xFF]), OsString::from("1")];
        let parsed = Arguments::parse(&raw);
        assert_eq!(parsed, Err(ArgumentsError::InvalidEncoding { position: SAMPLES_POSITION }));
    }

    #[test]
    fn run_rejects_the_command_line_before_it_measures() {
        let mut output: Vec<u8> = Vec::new();
        let failure =
            run(&command_line(&["run", "0", "1"]), unread_clock, &System, &mut output).unwrap_err();
        assert_matches!(
            failure,
            RunError::InvalidArguments(ArgumentsError::InvalidNumber {
                position: SAMPLES_POSITION
            })
        );
        assert_eq!(output, b"");
    }

    #[test]
    fn run_reports_samples_the_allocator_refuses() {
        let samples = format!("{}", usize::MAX);
        let raw = command_line(&["run", &samples, "1"]);
        let failure = run(&raw, unread_clock, &System, &mut Vec::new()).unwrap_err();
        assert_matches!(failure, RunError::OutOfMemory);
    }

    #[test]
    fn nanoseconds_reads_a_duration_that_fits() {
        assert_eq!(nanoseconds(Duration::from_nanos(u64::MAX)).unwrap(), u64::MAX);
    }

    #[test]
    fn nanoseconds_rejects_a_duration_beyond_64_bits() {
        let failure = nanoseconds(Duration::MAX).unwrap_err();
        assert_matches!(failure, RunError::InvalidClockSample);
    }

    #[test]
    fn row_path_appends_the_row_and_the_suffix() {
        let path = row_path(Path::new("out/run"), Row::TimingSafeEql);
        assert_eq!(path, PathBuf::from("out/run-timing_safe_eql.bin"));
    }

    #[test]
    fn write_samples_writes_records_of_nine_bytes() {
        let samples = [
            Sample { class: 1, nanoseconds: 0x0102_0304_0506_0708 },
            Sample { class: 0, nanoseconds: 42 },
        ];
        let mut written: Vec<u8> = Vec::new();
        write_samples(&samples, &mut written).unwrap();
        let expected = [1, 8, 7, 6, 5, 4, 3, 2, 1, 0, 42, 0, 0, 0, 0, 0, 0, 0];
        assert_eq!(written, expected);
    }

    #[test]
    fn collecting_samples_makes_zero_global_and_exact_per_row_allocations() {
        let arguments = Arguments {
            prefix: PathBuf::from("run"),
            sample_count: NonZero::new(2).unwrap(),
            seed: 7,
        };
        #[expect(
            clippy::disallowed_methods,
            reason = "test passes the monotonic clock directly into collect"
        )]
        let clock: fn() -> Instant = Instant::now;
        let counting = Counting::new(&System);
        let before = CountingSystem::counts();
        let rows = collect(&arguments, clock, &counting).unwrap();
        let after = CountingSystem::counts();
        assert_eq!(rows.len(), constant_time::ROWS.len());
        assert!(rows.iter().all(|samples| samples.len() == 2));
        assert_eq!(after.since(before), AllocationCounts::ZERO);
        assert_eq!(counting.requests(), 1 + constant_time::ROWS.len());
    }

    #[test]
    fn writing_samples_reuses_the_warmed_output() {
        let samples = [Sample { class: 0, nanoseconds: 4 }, Sample { class: 1, nanoseconds: 7 }];
        let mut output = Vec::new();
        write_samples(&samples, &mut output).unwrap();
        output.clear();
        let before = CountingSystem::counts();
        write_samples(&samples, &mut output).unwrap();
        let after = CountingSystem::counts();
        assert_eq!(output.len(), 18);
        assert_eq!(after.since(before), AllocationCounts::ZERO);
    }

    #[test]
    fn write_samples_reports_a_file_that_cannot_be_written() {
        let samples = [Sample { class: 1, nanoseconds: 1 }];
        let mut storage = [0_u8; 4];
        let mut writer: &mut [u8] = &mut storage;
        let failure = write_samples(&samples, &mut writer).unwrap_err();
        assert_matches!(failure, RunError::Write(_));
    }

    #[test]
    fn summarize_writes_the_summary_line() {
        let arguments = Arguments::parse(&command_line(&["out/run", "16", "9"])).unwrap();
        let mut output: Vec<u8> = Vec::new();
        summarize(&arguments, &mut output).unwrap();
        assert_eq!(output, b"constant_time_samples prefix=out/run samples=16 seed=0x9\n");
    }

    #[test]
    fn summarize_reports_output_that_cannot_be_written() {
        let arguments = Arguments::parse(&command_line(&["run", "16", "1"])).unwrap();
        let mut storage = [0_u8; 4];
        let mut output: &mut [u8] = &mut storage;
        let failure = summarize(&arguments, &mut output).unwrap_err();
        assert_matches!(failure, RunError::Output(_));
    }

    #[test]
    fn report_writes_the_failure_and_its_source() {
        let failure = RunError::InvalidArguments(ArgumentsError::CountMismatch { count: 1 });
        let mut diagnostics: Vec<u8> = Vec::new();
        let code = report(&failure, &mut diagnostics);
        assert_eq!(code, ExitCode::from(EXIT_USAGE));
        let expected = format!("constant_time_host: {USAGE}: expected 3 arguments, found 1\n");
        assert_eq!(String::from_utf8(diagnostics).unwrap(), expected);
    }

    #[test]
    fn report_returns_the_failure_code_for_a_measurement_error() {
        for failure in [RunError::InvalidClockSample, RunError::OutOfMemory] {
            assert_eq!(report(&failure, &mut io::sink()), ExitCode::from(EXIT_FAILURE));
        }
    }

    #[global_allocator]
    static HEAP: CountingSystem = CountingSystem;
}
