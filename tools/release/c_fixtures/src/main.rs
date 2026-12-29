//! Writes the C test fixtures, `c_fixtures.h` and `c_fixtures.c`, into the directory named on
//! the command line: the pinned metadata and its offsets, the shared vectors as byte arrays, and
//! the metadata proofs generated from the bit-sequence metadata patch sets.

#![forbid(unsafe_code)]

use core::hash::BuildHasher;
use std::backtrace::Backtrace;
use std::env;
use std::ffi::OsString;
use std::fs::{self, DirBuilder, File};
use std::hash::RandomState;
use std::io::{self, Write};
use std::panic::{self, PanicHookInfo};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use bittensor_metadata::decode::census::SizeError;
use bittensor_metadata::decode::header::HeaderError;
use bittensor_metadata::decode::{DecodeError, OpenError, QueryError, VariantError};
use bittensor_metadata::proof::GenerateError;
use vectors::table::{HexError, IntegerError};

use crate::error::FixtureError;

mod bits;
mod emit;
mod error;
mod fixtures;
mod transactions;

/// Exit code when the fixtures cannot be generated or written.
const EXIT_FAILURE: u8 = 1;

/// Exit code when the command line is rejected.
const EXIT_USAGE: u8 = 2;

/// The name of the header.
const HEADER_NAME: &str = "c_fixtures.h";

/// The name of the source.
const SOURCE_NAME: &str = "c_fixtures.c";

/// Reasons the program fails.
#[derive(Debug)]
enum RunError {
    /// The fixtures cannot be generated.
    Generate(FixtureError),
    /// The command line does not name one directory.
    InvalidArguments {
        /// Number of arguments given.
        count: usize,
    },
    /// The directory or a file cannot be written.
    Write(io::Error),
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
        reason = "main is the composition root: it alone seeds the staging-file hasher"
    )]
    let keys = RandomState::new();
    match run(&raw, &keys) {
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

/// Writes the header and the source of the fixtures into the directory `raw` names, creating
/// it where it does not exist.
fn run<S: BuildHasher>(raw: &[OsString], keys: &S) -> Result<(), RunError> {
    let [directory] = raw else { return Err(RunError::InvalidArguments { count: raw.len() }) };
    let fixtures = fixtures::generate().map_err(RunError::Generate)?;
    let directory = Path::new(directory);
    DirBuilder::new().recursive(true).create(directory).map_err(RunError::Write)?;
    let (header, source) = fixtures.into_texts();
    replace(&directory.join(HEADER_NAME), header.as_bytes(), keys).map_err(RunError::Write)?;
    replace(&directory.join(SOURCE_NAME), source.as_bytes(), keys).map_err(RunError::Write)?;
    Ok(())
}

/// Replaces `target` with `content` through a staging file beside it so a reader sees the old
/// content or the new.
fn replace<S: BuildHasher>(target: &Path, content: &[u8], keys: &S) -> io::Result<()> {
    let mut name = OsString::from(target);
    name.push(format!(".{:016x}", keys.hash_one(target)));
    let staging = PathBuf::from(name);
    let file = File::create_new(&staging)?;
    let replaced = write_synced(file, content).and_then(|()| fs::rename(&staging, target));
    if replaced.is_err() {
        // reason: the first failure is reported; any leftover staging file is named for its target.
        fs::remove_file(&staging).unwrap_or(());
    }
    replaced
}

/// Writes `content` to `file`, syncs it to storage, and closes it.
fn write_synced(mut file: File, content: &[u8]) -> io::Result<()> {
    file.write_all(content)?;
    file.sync_all()
}

/// Describes `failure` on `diagnostics` and returns the exit code for it.
fn report<W: Write>(failure: &RunError, diagnostics: &mut W) -> ExitCode {
    match failure {
        RunError::Generate(source) => report_fixture(source, diagnostics),
        RunError::InvalidArguments { count } => describe(
            format_args!("usage: c_fixtures <directory> (given {count} arguments)"),
            EXIT_USAGE,
            diagnostics,
        ),
        RunError::Write(source) => {
            describe(format_args!("cannot write the fixtures: {source}"), EXIT_FAILURE, diagnostics)
        }
    }
}

/// Describes a fixture generation failure and its wrapped workspace error.
fn report_fixture<W: Write>(failure: &FixtureError, diagnostics: &mut W) -> ExitCode {
    match *failure {
        FixtureError::Empty => describe_fixture(format_args!("a fixture is empty"), diagnostics),
        FixtureError::Format(source) => {
            describe_fixture(format_args!("a fixture cannot be formatted: {source}"), diagnostics)
        }
        FixtureError::Generate(source) => describe_fixture(
            format_args!("a proof cannot be generated: {}", generate_message(source)),
            diagnostics,
        ),
        FixtureError::Hex(source) => describe_hex(&source, diagnostics),
        FixtureError::Integer(source) => describe_integer(source, diagnostics),
        FixtureError::Mismatch => describe_fixture(
            format_args!("the parts of a patched metadata do not join into it"),
            diagnostics,
        ),
        FixtureError::MissingField(field) => {
            describe_fixture(format_args!("a table has no field {field}"), diagnostics)
        }
        FixtureError::MissingRow => {
            describe_fixture(format_args!("a table has no such row"), diagnostics)
        }
        FixtureError::MissingItem => {
            describe_fixture(format_args!("the metadata or the vectors lack an item"), diagnostics)
        }
        FixtureError::Open(source) => describe_open(source, diagnostics),
        FixtureError::Overflow => describe_fixture(format_args!("a size overflows"), diagnostics),
        FixtureError::Query(source) => describe_fixture(
            format_args!("the metadata cannot be queried: {}", query_message(source)),
            diagnostics,
        ),
        FixtureError::Size(SizeError::InvalidHeader(source)) => {
            describe_header("the metadata workspace cannot be measured", source, diagnostics)
        }
        FixtureError::Size(SizeError::MalformedMetadata(source)) => {
            describe_decode("the metadata workspace cannot be measured", source, diagnostics)
        }
        FixtureError::Variant(source) => describe_fixture(
            format_args!("an enum of the metadata cannot be read: {}", variant_message(source)),
            diagnostics,
        ),
    }
}

/// Describes a hex decoding failure.
fn describe_hex<W: Write>(failure: &HexError, diagnostics: &mut W) -> ExitCode {
    match *failure {
        HexError::LengthMismatch { expected, found } => describe_fixture(
            format_args!("a cell is not hex: encodes {found} bytes where {expected} are required"),
            diagnostics,
        ),
        HexError::MalformedByte { index } => describe_fixture(
            format_args!("a cell is not hex: byte {index} is not lowercase hex"),
            diagnostics,
        ),
        HexError::MissingDigit => describe_fixture(
            format_args!("a cell is not hex: odd number of hex digits"),
            diagnostics,
        ),
    }
}

/// Describes an unsigned integer parsing failure.
fn describe_integer<W: Write>(failure: IntegerError, diagnostics: &mut W) -> ExitCode {
    match failure {
        IntegerError::IntegerOverflow => describe_fixture(
            format_args!("a cell is not an unsigned integer: integer overflow"),
            diagnostics,
        ),
        IntegerError::InvalidDigit { offset } => describe_fixture(
            format_args!("a cell is not an unsigned integer: invalid digit at offset {offset}"),
            diagnostics,
        ),
        IntegerError::MissingDigits => describe_fixture(
            format_args!("a cell is not an unsigned integer: cell holds no digit"),
            diagnostics,
        ),
    }
}

/// Describes a metadata open failure.
fn describe_open<W: Write>(failure: OpenError, diagnostics: &mut W) -> ExitCode {
    match failure {
        OpenError::InsufficientWorkspace => describe_fixture(
            format_args!("the metadata cannot be opened: workspace is too short"),
            diagnostics,
        ),
        OpenError::InvalidHeader(source) => {
            describe_header("the metadata cannot be opened", source, diagnostics)
        }
        OpenError::MalformedMetadata(source) => {
            describe_decode("the metadata cannot be opened", source, diagnostics)
        }
    }
}

/// Human-readable description of a metadata lookup failure.
const fn query_message(failure: QueryError) -> &'static str {
    match failure {
        QueryError::Malformed => "metadata or workspace is malformed",
        QueryError::UnknownType => "unknown type id",
    }
}

/// Human-readable description of a metadata variant lookup failure.
const fn variant_message(failure: VariantError) -> &'static str {
    match failure {
        VariantError::Malformed => "metadata is malformed",
        VariantError::NotVariant => "type is not a variant",
        VariantError::UnknownType => "unknown type id",
        VariantError::VariantNotFound => "variant not found",
    }
}

/// Describes a metadata header failure under `operation`.
fn describe_header<W: Write>(
    operation: &str,
    failure: HeaderError,
    diagnostics: &mut W,
) -> ExitCode {
    match failure {
        HeaderError::InvalidMagic => describe_fixture(
            format_args!("{operation}: metadata does not open with magic `meta`"),
            diagnostics,
        ),
        HeaderError::UnexpectedEnd => describe_fixture(
            format_args!("{operation}: metadata ends before its version"),
            diagnostics,
        ),
        HeaderError::UnsupportedVersion { version } => describe_fixture(
            format_args!("{operation}: metadata version {version} is unsupported"),
            diagnostics,
        ),
    }
}

/// Describes a metadata decode failure under `operation`.
fn describe_decode<W: Write>(
    operation: &str,
    failure: DecodeError,
    diagnostics: &mut W,
) -> ExitCode {
    match failure {
        DecodeError::Malformed => {
            describe_fixture(format_args!("{operation}: metadata is malformed"), diagnostics)
        }
        DecodeError::UnknownStorageEntryType { index } => describe_fixture(
            format_args!("{operation}: storage entry type {index} is unknown"),
            diagnostics,
        ),
        DecodeError::UnknownStorageHasher { index } => describe_fixture(
            format_args!("{operation}: storage hasher {index} is unknown"),
            diagnostics,
        ),
        DecodeError::UnknownTypeDef { index } => describe_fixture(
            format_args!("{operation}: type definition kind {index} is unknown"),
            diagnostics,
        ),
    }
}

/// Human-readable description of a proof generation failure.
const fn generate_message(failure: GenerateError) -> &'static str {
    match failure {
        GenerateError::ScratchTooSmall => "scratch is too small",
        GenerateError::InvalidCompactPrimitive => "compact wraps no unsigned integer",
        GenerateError::InvalidField => "value does not encode its type",
        GenerateError::InvalidPrimitive => "compact wraps no single primitive",
        GenerateError::InvalidSpecName => "spec name is not UTF-8",
        GenerateError::InvalidTokenSymbol => "token symbol is not UTF-8",
        GenerateError::Malformed => "metadata or value is malformed",
        GenerateError::MissingLeaf => "proof has no leaf",
        GenerateError::NestingTooDeep => "type nesting exceeds the limit",
        GenerateError::OutputTooSmall => "output is smaller than the proof",
        GenerateError::Overflow => "size overflows",
        GenerateError::ProofGeometryMismatch => "proof tree does not match its measurement",
        GenerateError::UnknownType => "type id names no registered type",
        GenerateError::UnsupportedExtrinsicVersion => {
            "metadata has no extrinsic version 4 extensions"
        }
    }
}

/// Describes a failure to generate the fixtures.
fn describe_fixture<W: Write>(message: core::fmt::Arguments<'_>, diagnostics: &mut W) -> ExitCode {
    describe(format_args!("cannot generate the fixtures: {message}"), EXIT_FAILURE, diagnostics)
}

/// Writes a diagnostic and returns its exit code.
fn describe<W: Write>(
    message: core::fmt::Arguments<'_>,
    code: u8,
    diagnostics: &mut W,
) -> ExitCode {
    // reason: standard error is the last channel; a failed write has nowhere to be reported.
    writeln!(diagnostics, "c_fixtures: {message}").unwrap_or(());
    ExitCode::from(code)
}

/// Writes the message and the place of a crash, and the calls that led to it, to standard error.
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

#[cfg(test)]
mod tests {
    use core::hash::BuildHasherDefault;
    use std::hash::DefaultHasher;

    use allocators::CountingSystem;

    use super::*;

    #[test]
    fn a_command_line_without_exactly_one_directory_is_a_usage_error() {
        let keys = BuildHasherDefault::<DefaultHasher>::new();
        let failure = run(&[], &keys).unwrap_err();
        assert!(matches!(failure, RunError::InvalidArguments { count: 0 }));
        let mut diagnostics = Vec::new();
        assert_eq!(report(&failure, &mut diagnostics), ExitCode::from(EXIT_USAGE));
        assert_eq!(
            String::from_utf8(diagnostics).unwrap(),
            "c_fixtures: usage: c_fixtures <directory> (given 0 arguments)\n"
        );
    }

    #[test]
    fn the_fixtures_open_and_close_the_header_and_include_it_from_the_source() {
        let (header, source) = fixtures::generate().unwrap().into_texts();
        assert!(header.starts_with("#ifndef C_FIXTURES_H\n#define C_FIXTURES_H\n"));
        assert!(header.ends_with("#endif\n"));
        assert!(source.starts_with("#include \"c_fixtures.h\"\n#include <string.h>\n"));
    }

    #[test]
    fn report_describes_wrapped_workspace_errors() {
        let mut diagnostics = Vec::new();
        let failure = RunError::Generate(FixtureError::Open(OpenError::InvalidHeader(
            HeaderError::UnsupportedVersion { version: 14 },
        )));
        assert_eq!(report(&failure, &mut diagnostics), ExitCode::from(EXIT_FAILURE));
        assert_eq!(
            String::from_utf8(diagnostics).unwrap(),
            "c_fixtures: cannot generate the fixtures: the metadata cannot be opened: metadata version 14 is unsupported\n"
        );
    }

    #[global_allocator]
    static HEAP: CountingSystem = CountingSystem;
}
