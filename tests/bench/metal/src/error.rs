//! Errors returned by benchmark preparation, execution, measurement and output.

use std::io;

/// Reasons the command line is rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ArgumentsError {
    /// An argument is not Unicode text.
    InvalidEncoding {
        /// One-based position of the argument.
        position: usize,
    },
    /// An argument names no benchmark case.
    UnknownCase {
        /// One-based position of the argument.
        position: usize,
    },
}

/// Reasons a benchmark fails during setup, execution or serialization.
#[derive(Debug)]
pub(crate) enum BenchError {
    /// The command line is rejected.
    InvalidArguments(ArgumentsError),
    /// The clock went backwards or a duration exceeded 64 bits of nanoseconds.
    InvalidClockSample,
    /// A fixture vector is missing or malformed.
    InvalidFixture,
    /// A protocol operation returned an unexpected error.
    InvalidOperation,
    /// A benchmark case requested zero operations per sample.
    InvalidOperationCount,
    /// JSON output exceeded its nesting limit.
    NestingTooDeep,
    /// Standard output cannot be written.
    Output(io::Error),
    /// A benchmark run produced an unexpected output or checksum.
    OutputMismatch,
}
