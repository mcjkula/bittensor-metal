//! Benchmarks the Bittensor Metal protocol crates and writes a JSON array of
//! measurements to standard output.
//!
//! Pass zero arguments to run all 63 cases, or one or more case names to run
//! only those cases in canonical order.

#![forbid(unsafe_code)]

mod cases;
mod error;
mod json;
mod measure;
mod vector;

use core::num::NonZero;
use std::backtrace::Backtrace;
use std::env;
use std::ffi::{OsStr, OsString};
use std::io::{self, BufWriter, Write};
use std::panic::{self, PanicHookInfo};
use std::process::ExitCode;
use std::time::Instant;

use crate::cases::CaseId;
use crate::error::{ArgumentsError, BenchError};
use crate::json::Json;
use crate::measure::{Clock, Measurement};

/// Exit code when benchmark execution or output fails.
const EXIT_FAILURE: u8 = 1;

/// Exit code when the command line is rejected.
const EXIT_USAGE: u8 = 2;

/// Usage line written ahead of a rejected command line.
const USAGE: &str = "usage: bench [case_name...]";

/// Monotonic wall clock anchored at process startup in `main`.
struct MonotonicClock {
    /// Process start instant.
    epoch: Instant,
    /// Clock reader injected by `main`.
    now: fn() -> Instant,
}

impl Clock for MonotonicClock {
    fn now_nanos(&mut self) -> Result<u64, BenchError> {
        let elapsed = (self.now)()
            .checked_duration_since(self.epoch)
            .ok_or(BenchError::InvalidClockSample)?;
        u64::try_from(elapsed.as_nanos()).map_err(|_overflow| BenchError::InvalidClockSample)
    }
}

/// Parsed command-line selection of benchmark cases.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Arguments {
    /// Selected benchmark cases; empty selects every case.
    cases: Vec<CaseId>,
}

impl Arguments {
    /// Parses optional case-name positional arguments following the program name.
    fn parse(raw: &[OsString]) -> Result<Self, ArgumentsError> {
        let mut cases = Vec::with_capacity(raw.len());
        for (index, item) in raw.iter().enumerate() {
            let position = index.saturating_add(1);
            let name = text(item, position)?;
            let case = CaseId::parse(name).ok_or(ArgumentsError::UnknownCase { position })?;
            cases.push(case);
        }
        Ok(Self { cases })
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
    let mut clock = MonotonicClock { epoch: Instant::now(), now: Instant::now };
    let Some(sample_count) = NonZero::new(measure::SAMPLE_COUNT) else {
        return ExitCode::from(EXIT_FAILURE);
    };
    match run(&raw, sample_count, &mut clock, &mut output) {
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

/// Parses `raw`, runs the selected benchmark cases with `sample_count` samples, writes JSON to
/// `output`, and flushes `output`.
fn run<C: Clock, W: Write>(
    raw: &[OsString],
    sample_count: NonZero<usize>,
    clock: &mut C,
    output: &mut W,
) -> Result<(), BenchError> {
    let arguments = Arguments::parse(raw).map_err(BenchError::InvalidArguments)?;
    let measurements = cases::run_suite(&arguments.cases, sample_count, clock)?;
    let document = Json::Array(measurements.iter().map(Measurement::to_json).collect());
    json::write_document(output, &document)?;
    output.flush().map_err(BenchError::Output)
}

/// Describes `failure` on `diagnostics` and returns its exit code.
fn report<W: Write>(failure: &BenchError, diagnostics: &mut W) -> ExitCode {
    let (written, code) = match failure {
        BenchError::InvalidArguments(ArgumentsError::InvalidEncoding { position }) => (
            writeln!(diagnostics, "bench: {USAGE}: argument {position} is not Unicode text"),
            EXIT_USAGE,
        ),
        BenchError::InvalidArguments(ArgumentsError::UnknownCase { position }) => (
            writeln!(diagnostics, "bench: {USAGE}: argument {position} names no benchmark case"),
            EXIT_USAGE,
        ),
        BenchError::InvalidOperationCount => {
            (writeln!(diagnostics, "bench: case declared zero operations"), EXIT_FAILURE)
        }
        BenchError::InvalidClockSample => {
            (writeln!(diagnostics, "bench: clock produced an out-of-range duration"), EXIT_FAILURE)
        }
        BenchError::InvalidFixture => (
            writeln!(diagnostics, "bench: benchmark fixture is missing or malformed"),
            EXIT_FAILURE,
        ),
        BenchError::InvalidOperation => {
            (writeln!(diagnostics, "bench: benchmark operation failed"), EXIT_FAILURE)
        }
        BenchError::OutputMismatch => {
            (writeln!(diagnostics, "bench: benchmark observation did not match"), EXIT_FAILURE)
        }
        BenchError::NestingTooDeep => {
            (writeln!(diagnostics, "bench: JSON output exceeded nesting limit"), EXIT_FAILURE)
        }
        BenchError::Output(source) => (
            writeln!(diagnostics, "bench: cannot write to standard output: {source}"),
            EXIT_FAILURE,
        ),
    };
    // reason: standard error is the last channel; a failed write has nowhere to be reported.
    written.unwrap_or(());
    ExitCode::from(code)
}

/// Writes the panic message and backtrace to standard error.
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

/// Decodes one command-line argument as UTF-8 text.
fn text(raw: &OsStr, position: usize) -> Result<&str, ArgumentsError> {
    raw.to_str().ok_or(ArgumentsError::InvalidEncoding { position })
}

#[cfg(test)]
mod tests {
    use core::assert_matches;
    use std::os::unix::ffi::OsStringExt as _;

    use super::*;

    /// Deterministic clock advancing by 100 nanoseconds per reading.
    struct TestClock {
        /// Current nanosecond reading.
        nanos: u64,
    }

    impl Clock for TestClock {
        fn now_nanos(&mut self) -> Result<u64, BenchError> {
            let current = self.nanos;
            self.nanos = self.nanos.saturating_add(100);
            Ok(current)
        }
    }

    /// Converts a slice of string literals into `OsString` arguments.
    fn command_line(raw: &[&str]) -> Vec<OsString> {
        raw.iter().map(OsString::from).collect()
    }

    #[test]
    fn parse_accepts_empty_selection_and_known_case_names() {
        assert_eq!(Arguments::parse(&[]), Ok(Arguments { cases: Vec::new() }));
        let parsed = Arguments::parse(&command_line(&[
            "scale.compact.decode_bounded.u32_batch",
            "rpc.response.envelope",
        ]))
        .unwrap();
        assert_eq!(
            parsed.cases,
            vec![CaseId::ScaleCompactDecodeBoundedU32Batch, CaseId::RpcResponseEnvelope]
        );
    }

    #[test]
    fn parse_rejects_unknown_case_and_non_unicode_arguments() {
        let unknown = Arguments::parse(&command_line(&["does.not.exist"]));
        assert_eq!(unknown, Err(ArgumentsError::UnknownCase { position: 1 }));
        let bad = [OsString::from_vec(vec![0xFF])];
        assert_eq!(Arguments::parse(&bad), Err(ArgumentsError::InvalidEncoding { position: 1 }));
    }

    #[test]
    fn all_63_benchmark_cases_execute_and_emit_valid_json() {
        assert_eq!(cases::ALL_CASES.len(), 63);
        let mut output = Vec::new();
        let mut clock = TestClock { nanos: 0 };
        run(&[], NonZero::new(1).unwrap(), &mut clock, &mut output).unwrap();
        let text = String::from_utf8(output).unwrap();
        assert!(text.starts_with('['));
        assert!(text.ends_with("]\n"));
        for &(_, name) in cases::ALL_CASES {
            let needle = format!("\"case\":\"{name}\"");
            assert!(text.contains(&needle), "missing case {name} in output");
        }
    }

    #[test]
    fn run_filters_selected_cases_and_reports_output_errors() {
        let mut output = Vec::new();
        let mut clock = TestClock { nanos: 0 };
        run(
            &command_line(&["rpc.response.envelope"]),
            NonZero::new(1).unwrap(),
            &mut clock,
            &mut output,
        )
        .unwrap();
        let text = String::from_utf8(output).unwrap();
        assert!(text.contains("\"case\":\"rpc.response.envelope\""));
        assert!(!text.contains("\"case\":\"rpc.response.hex_2k\""));

        let mut tiny = [0_u8; 4];
        let mut sink: &mut [u8] = &mut tiny;
        let failure = run(
            &command_line(&["rpc.response.envelope"]),
            NonZero::new(1).unwrap(),
            &mut clock,
            &mut sink,
        )
        .unwrap_err();
        assert_matches!(failure, BenchError::Output(_));
    }

    #[test]
    fn report_selects_exit_codes_for_usage_and_runtime_errors() {
        let mut diagnostics = Vec::new();
        let code = report(
            &BenchError::InvalidArguments(ArgumentsError::UnknownCase { position: 2 }),
            &mut diagnostics,
        );
        assert_eq!(code, ExitCode::from(EXIT_USAGE));
        let text = String::from_utf8(diagnostics).unwrap();
        assert!(text.contains("argument 2 names no benchmark case"));

        for failure in [
            BenchError::InvalidOperationCount,
            BenchError::InvalidClockSample,
            BenchError::InvalidFixture,
            BenchError::InvalidOperation,
            BenchError::OutputMismatch,
            BenchError::NestingTooDeep,
        ] {
            assert_eq!(report(&failure, &mut io::sink()), ExitCode::from(EXIT_FAILURE));
        }
    }
}
