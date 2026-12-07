//! Builds a deterministic POSIX.1-1988 `ustar` source archive containing every git-tracked file
//! of a checkout plus the vendored dependencies prepared by `cargo vendor --locked
//! --versioned-dirs`.
//!
//! ```text
//! source_package --root <directory> --vendor <directory> --prefix <name> --output <archive>
//! ```
//!
//! Only the tracked files returned by `git ls-files --cached -z` and the isolated vendor
//! directory enter the archive, so untracked files in the checkout root are excluded by
//! construction.

#![forbid(unsafe_code)]

use core::hash::BuildHasher;
use std::env;
use std::ffi::{OsStr, OsString};
use std::hash::RandomState;
use std::io::{self, Write};
use std::os::unix::ffi::OsStrExt as _;
use std::path::Path;
use std::process::ExitCode;

use crate::manifest::{Limits, ManifestError, ManifestLocation};
use crate::ustar::UstarError;

mod manifest;
mod ustar;

/// Exit code when archiving fails.
const EXIT_FAILURE: u8 = 1;

/// Exit code when the command line is rejected.
const EXIT_USAGE: u8 = 2;

/// The usage line.
const USAGE: &str =
    "usage: source_package --root ROOT --vendor VENDOR --prefix PREFIX --output OUTPUT";

/// The argument after which no option follows.
const END_OF_OPTIONS: &str = "--";

/// Parsed command-line options.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Arguments<'raw> {
    /// Destination archive path.
    output: &'raw Path,
    /// Top-level directory name inside the archive.
    prefix: &'raw str,
    /// Repository checkout root.
    root: &'raw Path,
    /// Directory of vendored dependencies mounted at `vendor/`.
    vendor: &'raw Path,
}

/// Raw option slots collected during command-line parsing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Options<'raw> {
    /// Value of `--output`.
    output: Option<&'raw OsStr>,
    /// Value of `--prefix`.
    prefix: Option<&'raw OsStr>,
    /// Value of `--root`.
    root: Option<&'raw OsStr>,
    /// Value of `--vendor`.
    vendor: Option<&'raw OsStr>,
}

impl<'raw> Options<'raw> {
    /// Empty option table before parsing.
    const EMPTY: Self = Self { output: None, prefix: None, root: None, vendor: None };

    /// Mutable slot for `name`, or `None` when `name` is not a known option.
    const fn slot(&mut self, name: &[u8]) -> Option<&mut Option<&'raw OsStr>> {
        match name {
            b"--output" => Some(&mut self.output),
            b"--prefix" => Some(&mut self.prefix),
            b"--root" => Some(&mut self.root),
            b"--vendor" => Some(&mut self.vendor),
            _ => None,
        }
    }
}

impl<'raw> Arguments<'raw> {
    /// Parses the arguments that follow the program name.
    fn parse(raw: &'raw [OsString]) -> Result<Self, ArgumentsError> {
        let mut options = Options::EMPTY;
        let mut arguments = (1_usize..).zip(raw);
        // Bound: each pass consumes one or two arguments from `raw`.
        while let Some((position, argument)) = arguments.next() {
            let bytes = argument.as_bytes();
            if !bytes.starts_with(b"-") || bytes == b"-" || argument == END_OF_OPTIONS {
                return Err(ArgumentsError::UnexpectedArgument { position });
            }
            let (name, inline) = match bytes.iter().position(|&byte| byte == b'=') {
                Some(equals) => (bytes.get(..equals), bytes.get(equals.saturating_add(1_usize)..)),
                None => (Some(bytes), None),
            };
            let slot = name.and_then(|option_name| options.slot(option_name));
            let Some(slot) = slot else { return Err(ArgumentsError::UnknownOption { position }) };
            if slot.is_some() {
                return Err(ArgumentsError::DuplicateOption { position });
            }
            let value = match inline {
                Some(value) => Some(OsStr::from_bytes(value)),
                None => arguments
                    .next()
                    .map(|(_, value)| value.as_os_str())
                    .filter(|value| is_value(value)),
            };
            *slot = Some(value.ok_or(ArgumentsError::MissingValue { position })?);
        }
        let prefix_raw =
            options.prefix.ok_or(ArgumentsError::MissingOption { name: "--prefix" })?;
        let prefix = validate_prefix(prefix_raw)?;
        Ok(Self {
            output: required_path(options.output, "--output")?,
            prefix,
            root: required_path(options.root, "--root")?,
            vendor: required_path(options.vendor, "--vendor")?,
        })
    }
}

/// Reasons a command line is rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ArgumentsError {
    /// An option was given more than once.
    DuplicateOption {
        /// One-based position of the duplicate option.
        position: usize,
    },
    /// `--prefix` is empty, non-UTF-8, `.`, `..`, or contains `/` or NUL.
    InvalidPrefix,
    /// A required option was omitted.
    MissingOption {
        /// Name of the missing option.
        name: &'static str,
    },
    /// An option lacked its value.
    MissingValue {
        /// One-based position of the option.
        position: usize,
    },
    /// A positional argument or `--` was given.
    UnexpectedArgument {
        /// One-based position of the unexpected argument.
        position: usize,
    },
    /// An unrecognized option starting with `-` was given.
    UnknownOption {
        /// One-based position of the unknown option.
        position: usize,
    },
}

/// Reasons building the source archive fails.
#[derive(Debug)]
enum RunError {
    /// Writing the archive failed.
    Archive(UstarError),
    /// Reading the current working directory failed.
    CurrentDirectory(io::Error),
    /// The command line is rejected.
    InvalidArguments(ArgumentsError),
    /// Collecting tracked or vendored entries failed.
    Manifest(ManifestError),
}

fn main() -> ExitCode {
    #[expect(
        clippy::disallowed_methods,
        reason = "main is the composition root: it alone reads the command line"
    )]
    let raw: Vec<OsString> = env::args_os().skip(1).collect();
    #[expect(
        clippy::disallowed_methods,
        reason = "main is the composition root: it alone reads the working directory"
    )]
    let cwd = env::current_dir();
    #[expect(
        clippy::disallowed_methods,
        reason = "main is the composition root: it alone draws staging-file entropy"
    )]
    let keys = RandomState::new();
    let result = match cwd {
        Ok(cwd) => run(&raw, &cwd, &keys),
        Err(source) => Err(RunError::CurrentDirectory(source)),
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

/// Builds the source archive named by `raw`, resolving relative paths against `cwd` and naming
/// atomic staging files with `keys`.
fn run<S: BuildHasher>(raw: &[OsString], cwd: &Path, keys: &S) -> Result<(), RunError> {
    let arguments = Arguments::parse(raw).map_err(RunError::InvalidArguments)?;
    let root = cwd.join(arguments.root);
    let vendor = cwd.join(arguments.vendor);
    let output = cwd.join(arguments.output);
    let tracked = manifest::git_tracked_files(&root, manifest::MAX_FILE_LIST_BYTES)
        .map_err(RunError::Manifest)?;
    let entries = manifest::collect(&root, &tracked, &vendor, &Limits::STANDARD)
        .map_err(RunError::Manifest)?;
    ustar::write_atomic(&output, arguments.prefix, &entries, keys).map_err(RunError::Archive)
}

/// Whether `argument` can be consumed as an option value rather than another option.
fn is_value(argument: &OsStr) -> bool {
    let bytes = argument.as_bytes();
    !bytes.starts_with(b"-") || bytes == b"-"
}

/// Returns `value` as a `Path`, or [`ArgumentsError::MissingOption`] when absent.
fn required_path<'raw>(
    value: Option<&'raw OsStr>,
    name: &'static str,
) -> Result<&'raw Path, ArgumentsError> {
    value.map(Path::new).ok_or(ArgumentsError::MissingOption { name })
}

/// Validates that `--prefix` is a single non-empty UTF-8 directory name.
fn validate_prefix(raw: &OsStr) -> Result<&str, ArgumentsError> {
    let text = raw.to_str().ok_or(ArgumentsError::InvalidPrefix)?;
    let is_special = text.is_empty() || text == "." || text == "..";
    let has_forbidden = text.as_bytes().contains(&b'/') || text.as_bytes().contains(&0_u8);
    if is_special || has_forbidden {
        return Err(ArgumentsError::InvalidPrefix);
    }
    Ok(text)
}

/// Describes `failure` on `diagnostics` and returns its exit code.
fn report<W: Write>(failure: &RunError, diagnostics: &mut W) -> ExitCode {
    match failure {
        RunError::Archive(source) => report_archive(source, diagnostics),
        RunError::CurrentDirectory(source) => describe(
            format_args!("cannot read the working directory: {source}"),
            EXIT_FAILURE,
            diagnostics,
        ),
        RunError::InvalidArguments(source) => report_arguments(source, diagnostics),
        RunError::Manifest(source) => report_manifest(source, diagnostics),
    }
}

/// Describes a command-line rejection and returns [`EXIT_USAGE`].
fn report_arguments<W: Write>(failure: &ArgumentsError, diagnostics: &mut W) -> ExitCode {
    match *failure {
        ArgumentsError::DuplicateOption { position } => describe(
            format_args!("{USAGE}: argument {position} repeats an option"),
            EXIT_USAGE,
            diagnostics,
        ),
        ArgumentsError::InvalidPrefix => describe(
            format_args!("{USAGE}: --prefix must be a single directory name"),
            EXIT_USAGE,
            diagnostics,
        ),
        ArgumentsError::MissingOption { name } => {
            describe(format_args!("{USAGE}: {name} is required"), EXIT_USAGE, diagnostics)
        }
        ArgumentsError::MissingValue { position } => describe(
            format_args!("{USAGE}: argument {position} needs a value"),
            EXIT_USAGE,
            diagnostics,
        ),
        ArgumentsError::UnexpectedArgument { position } => describe(
            format_args!("{USAGE}: argument {position} is not an option"),
            EXIT_USAGE,
            diagnostics,
        ),
        ArgumentsError::UnknownOption { position } => describe(
            format_args!("{USAGE}: argument {position} is an unknown option"),
            EXIT_USAGE,
            diagnostics,
        ),
    }
}

/// Describes a manifest collection failure and returns [`EXIT_FAILURE`].
fn report_manifest<W: Write>(failure: &ManifestError, diagnostics: &mut W) -> ExitCode {
    match failure {
        ManifestError::DuplicatePath => describe(
            format_args!("two archive entries share the same path"),
            EXIT_FAILURE,
            diagnostics,
        ),
        ManifestError::EmptyManifest => {
            describe(format_args!("no tracked files were listed"), EXIT_FAILURE, diagnostics)
        }
        ManifestError::FileListTooLong => describe(
            format_args!("tracked file list exceeds {} bytes", manifest::MAX_FILE_LIST_BYTES),
            EXIT_FAILURE,
            diagnostics,
        ),
        ManifestError::FileTooLarge => describe(
            format_args!("a file exceeds the archive size limit"),
            EXIT_FAILURE,
            diagnostics,
        ),
        ManifestError::GitExited { exit_code: Some(code) } => {
            describe(format_args!("git ls-files exited with {code}"), EXIT_FAILURE, diagnostics)
        }
        ManifestError::GitExited { exit_code: None } => describe(
            format_args!("git ls-files terminated without an exit code"),
            EXIT_FAILURE,
            diagnostics,
        ),
        ManifestError::InvalidPath => {
            describe(format_args!("a manifest path is invalid"), EXIT_FAILURE, diagnostics)
        }
        ManifestError::MalformedFileList => describe(
            format_args!("git ls-files output is missing a terminating NUL"),
            EXIT_FAILURE,
            diagnostics,
        ),
        ManifestError::NestingTooDeep => describe(
            format_args!("the vendor directory nests deeper than the limit"),
            EXIT_FAILURE,
            diagnostics,
        ),
        ManifestError::NonUtf8Path(location) => describe(
            format_args!("a path in {} is not valid UTF-8", location_name(*location)),
            EXIT_FAILURE,
            diagnostics,
        ),
        ManifestError::Read { location, source } => describe(
            format_args!("cannot read {}: {source}", location_name(*location)),
            EXIT_FAILURE,
            diagnostics,
        ),
        ManifestError::Spawn(source) => {
            describe(format_args!("cannot run git ls-files: {source}"), EXIT_FAILURE, diagnostics)
        }
        ManifestError::Stat { location, source } => describe(
            format_args!("cannot inspect {}: {source}", location_name(*location)),
            EXIT_FAILURE,
            diagnostics,
        ),
        ManifestError::TooManyEntries => describe(
            format_args!("the archive manifest exceeds the entry limit"),
            EXIT_FAILURE,
            diagnostics,
        ),
        ManifestError::UnsupportedFileKind(location) => describe(
            format_args!("{} contains an unsupported file kind", location_name(*location)),
            EXIT_FAILURE,
            diagnostics,
        ),
    }
}

/// Describes an archive writing failure and returns [`EXIT_FAILURE`].
fn report_archive<W: Write>(failure: &UstarError, diagnostics: &mut W) -> ExitCode {
    match failure {
        UstarError::Create(source) => describe(
            format_args!("cannot create the staging archive: {source}"),
            EXIT_FAILURE,
            diagnostics,
        ),
        UstarError::InvalidPath => {
            describe(format_args!("an archive entry path is invalid"), EXIT_FAILURE, diagnostics)
        }
        UstarError::Open(source) => {
            describe(format_args!("cannot open an input file: {source}"), EXIT_FAILURE, diagnostics)
        }
        UstarError::PathTooLong => describe(
            format_args!("an archive path exceeds the ustar length limit"),
            EXIT_FAILURE,
            diagnostics,
        ),
        UstarError::Read(source) => {
            describe(format_args!("cannot read an input file: {source}"), EXIT_FAILURE, diagnostics)
        }
        UstarError::Rename(source) => describe(
            format_args!("cannot replace the output archive: {source}"),
            EXIT_FAILURE,
            diagnostics,
        ),
        UstarError::SizeMismatch { expected, found } => describe(
            format_args!("input file changed size: expected {expected} bytes, read {found}"),
            EXIT_FAILURE,
            diagnostics,
        ),
        UstarError::SizeTooLarge => describe(
            format_args!("an input file exceeds the ustar size limit"),
            EXIT_FAILURE,
            diagnostics,
        ),
        UstarError::Write(source) => {
            describe(format_args!("cannot write the archive: {source}"), EXIT_FAILURE, diagnostics)
        }
    }
}

/// Human-readable label for a manifest location.
const fn location_name(location: ManifestLocation) -> &'static str {
    match location {
        ManifestLocation::GitOutput => "git ls-files output",
        ManifestLocation::TrackedFile => "a tracked file",
        ManifestLocation::Vendor => "the vendor directory",
    }
}

/// Writes one diagnostic line and returns `code`.
fn describe<W: Write>(
    message: core::fmt::Arguments<'_>,
    code: u8,
    diagnostics: &mut W,
) -> ExitCode {
    // reason: standard error is the last channel; a failed write has nowhere to be reported.
    writeln!(diagnostics, "source_package: {message}").unwrap_or(());
    ExitCode::from(code)
}

#[cfg(test)]
mod tests {
    use core::hash::BuildHasherDefault;
    use std::collections::hash_map::DefaultHasher;
    use std::fs::{self, File, OpenOptions};
    use std::io::Read as _;

    use allocators::CountingSystem;

    use super::*;

    /// Converts string literals into raw `OsString` command-line arguments.
    fn command_line(arguments: &[&str]) -> Vec<OsString> {
        arguments.iter().map(OsString::from).collect()
    }

    /// Reads back a test archive written in the test's own scratch directory.
    fn read_test_archive(path: &Path) -> Vec<u8> {
        let mut bytes = Vec::new();
        let _: usize = File::open(path).unwrap().read_to_end(&mut bytes).unwrap();
        bytes
    }

    #[test]
    fn parse_reads_every_option_in_both_forms() {
        let raw = command_line(&[
            "--root=/repo",
            "--vendor",
            "/vendor",
            "--prefix=bittensor-metal-0.1.0",
            "--output",
            "out.tar",
        ]);
        let parsed = Arguments::parse(&raw).unwrap();
        assert_eq!(parsed.root, Path::new("/repo"));
        assert_eq!(parsed.vendor, Path::new("/vendor"));
        assert_eq!(parsed.prefix, "bittensor-metal-0.1.0");
        assert_eq!(parsed.output, Path::new("out.tar"));
    }

    #[test]
    fn parse_rejects_each_malformed_command_line() {
        let cases: [(&[&str], ArgumentsError); 10] = [
            (
                &["--root", "r", "--vendor", "v", "--output", "o"],
                ArgumentsError::MissingOption { name: "--prefix" },
            ),
            (
                &["--prefix", "p", "--vendor", "v", "--output", "o"],
                ArgumentsError::MissingOption { name: "--root" },
            ),
            (
                &["--prefix", "p", "--root", "r", "--output", "o"],
                ArgumentsError::MissingOption { name: "--vendor" },
            ),
            (
                &["--prefix", "p", "--root", "r", "--vendor", "v"],
                ArgumentsError::MissingOption { name: "--output" },
            ),
            (&["--root", "r", "--root", "r2"], ArgumentsError::DuplicateOption { position: 3 }),
            (&["--root", "--vendor"], ArgumentsError::MissingValue { position: 1 }),
            (&["--unknown", "x"], ArgumentsError::UnknownOption { position: 1 }),
            (&["positional"], ArgumentsError::UnexpectedArgument { position: 1 }),
            (&["--"], ArgumentsError::UnexpectedArgument { position: 1 }),
            (
                &["--prefix", "a/b", "--root", "r", "--vendor", "v", "--output", "o"],
                ArgumentsError::InvalidPrefix,
            ),
        ];
        for (raw, expected) in cases {
            assert_eq!(Arguments::parse(&command_line(raw)), Err(expected), "{raw:?}");
        }
        for bad_prefix in ["", ".", ".."] {
            let raw = command_line(&[
                "--prefix", bad_prefix, "--root", "r", "--vendor", "v", "--output", "o",
            ]);
            assert_eq!(Arguments::parse(&raw), Err(ArgumentsError::InvalidPrefix));
        }
    }

    #[test]
    fn run_produces_byte_identical_archives_across_two_runs() {
        let work = Path::new("/tmp/source-package-run-repro");
        if work.exists() {
            fs::remove_dir_all(work).unwrap();
        }
        let vendor = work.join("vendor");
        fs::create_dir_all(vendor.join("zeroize-1.9.1/src")).unwrap();
        let mut vendored = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(vendor.join("zeroize-1.9.1/src/lib.rs"))
            .unwrap();
        vendored.write_all(b"// zeroize stub\n").unwrap();

        let first_archive = work.join("first.tar");
        let second_archive = work.join("second.tar");
        let checkout = Path::new("../../..");
        let keys: BuildHasherDefault<DefaultHasher> = BuildHasherDefault::new();

        let first_args = command_line(&[
            "--root",
            checkout.to_str().unwrap(),
            "--vendor",
            vendor.to_str().unwrap(),
            "--prefix",
            "bittensor-metal-0.1.0",
            "--output",
            first_archive.to_str().unwrap(),
        ]);
        let second_args = command_line(&[
            "--root",
            checkout.to_str().unwrap(),
            "--vendor",
            vendor.to_str().unwrap(),
            "--prefix",
            "bittensor-metal-0.1.0",
            "--output",
            second_archive.to_str().unwrap(),
        ]);

        run(&first_args, Path::new("."), &keys).unwrap();
        run(&second_args, Path::new("."), &keys).unwrap();
        let first_bytes = read_test_archive(&first_archive);
        let second_bytes = read_test_archive(&second_archive);
        assert_eq!(first_bytes, second_bytes);
        assert!(first_bytes.len() > ustar::BLOCK_BYTES * 4);
        fs::remove_dir_all(work).unwrap();
    }

    #[test]
    fn report_returns_usage_and_failure_exit_codes_with_diagnostics() {
        let mut diagnostics = Vec::new();
        let usage = RunError::InvalidArguments(ArgumentsError::MissingOption { name: "--root" });
        assert_eq!(report(&usage, &mut diagnostics), ExitCode::from(EXIT_USAGE));
        assert!(String::from_utf8(diagnostics).unwrap().contains("--root is required"));

        let mut failure_diagnostics = Vec::new();
        let failure = RunError::Manifest(ManifestError::DuplicatePath);
        assert_eq!(report(&failure, &mut failure_diagnostics), ExitCode::from(EXIT_FAILURE));
        assert_eq!(
            String::from_utf8(failure_diagnostics).unwrap(),
            "source_package: two archive entries share the same path\n"
        );
    }

    #[global_allocator]
    static HEAP: CountingSystem = CountingSystem;
}
