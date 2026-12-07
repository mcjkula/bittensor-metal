//! Links the retained signing and traversal closures of the C interface against a Cortex-M33
//! archive and reports the allocated sections of each image and the inputs that fill them.
//!
//! This is `tests/freestanding/measure_signing.py`, with the same command line, programs, checks,
//! report and retained evidence files:
//!
//! ```text
//! measure [--cc <compiler>] --abi softfp|hard --archive <archive> --include <directory>
//!         --evidence <directory>
//! ```
//!
//! It runs from the checkout root, where it finds the consumers in `tests/freestanding/`, and
//! writes the report to standard output.

#![forbid(unsafe_code)]

use core::fmt;
use std::env;
use std::ffi::{OsStr, OsString};
use std::fs::{self, DirBuilder};
use std::io::{self, BufWriter, Write};
use std::os::unix::ffi::OsStrExt as _;
use std::os::unix::fs::DirBuilderExt as _;
use std::path::{Path, PathBuf};
use std::process::{self, ExitCode};

use crate::closure::{Image, Inputs};
use crate::command::Shell;
use crate::json::Json;

mod budget;
mod closure;
mod command;
mod json;
mod link_map;
mod path;
mod text;
mod wipe_stack;

/// Exit code when the measurement fails.
const EXIT_FAILURE: u8 = 1;

/// Exit code when the command line is rejected.
const EXIT_USAGE: u8 = 2;

/// Number of exit codes of a process; Python's `SystemExit` keeps a status modulo this.
const EXIT_CODE_COUNT: i32 = 256;

/// The usage line.
const USAGE: &str = "usage: measure [--cc CC] --abi {softfp,hard} --archive ARCHIVE --include INCLUDE --evidence EVIDENCE";

/// The compiler that `--cc` names when it is not given.
const DEFAULT_COMPILER: &str = "arm-none-eabi-gcc";

/// The argument after which no option follows.
const END_OF_OPTIONS: &str = "--";

/// The directory of the consumers, from the checkout root.
const SOURCE_DIRECTORY: &str = "tests/freestanding";

/// The package of this program, from the checkout root.
const TOOL_DIRECTORY: &str = "tools/release/measure";

/// The manifest of the package.
const TOOL_MANIFEST: &str = "Cargo.toml";

/// The source directory of the package.
const TOOL_SOURCE: &str = "src";

/// Most files that the source directory of the package may hold.
const MAX_TOOL_SOURCES: usize = 256;

/// Start of the name of the work directory.
const WORK_PREFIX: &str = "metal-signing-closures-";

/// Names tried for the work directory before the measurement gives up.
const WORK_ATTEMPTS: u32 = 100;

/// Mode of the work directory: the owner alone may use it.
const WORK_MODE: u32 = 0o700;

/// The floating-point ABI of the archive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Abi {
    /// Floating-point arguments in hardware registers.
    Hard,
    /// Floating-point instructions with arguments in integer registers.
    Softfp,
}

impl Abi {
    /// The name of the ABI on the command line, in the report, and in `-mfloat-abi`.
    const fn name(self) -> &'static str {
        match self {
            Self::Hard => "hard",
            Self::Softfp => "softfp",
        }
    }
}

/// What the command line asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Arguments<'raw> {
    /// The floating-point ABI of the archive.
    abi: Abi,
    /// The static library under measurement.
    archive: &'raw Path,
    /// The compiler, a path or a name looked up in `PATH`.
    cc: &'raw OsStr,
    /// The directory of the retained evidence files.
    evidence: &'raw Path,
    /// The directory of the C interface header.
    include: &'raw Path,
}

/// The options of the command line, each once at most.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Options<'raw> {
    /// The value of `--abi`.
    abi: Option<&'raw OsStr>,
    /// The value of `--archive`.
    archive: Option<&'raw OsStr>,
    /// The value of `--cc`.
    cc: Option<&'raw OsStr>,
    /// The value of `--evidence`.
    evidence: Option<&'raw OsStr>,
    /// The value of `--include`.
    include: Option<&'raw OsStr>,
}

impl<'raw> Options<'raw> {
    /// No option given.
    const EMPTY: Self = Self { abi: None, archive: None, cc: None, evidence: None, include: None };

    /// The slot of the option `name`, or `None` for a name that is not an option.
    const fn slot(&mut self, name: &[u8]) -> Option<&mut Option<&'raw OsStr>> {
        match name {
            b"--abi" => Some(&mut self.abi),
            b"--archive" => Some(&mut self.archive),
            b"--cc" => Some(&mut self.cc),
            b"--evidence" => Some(&mut self.evidence),
            b"--include" => Some(&mut self.include),
            _ => None,
        }
    }
}

impl<'raw> Arguments<'raw> {
    /// Parses the arguments that follow the program name. An option takes its value from the
    /// next argument or after `=`.
    fn parse(raw: &'raw [OsString]) -> Result<Self, ArgumentsError> {
        let mut options = Options::EMPTY;
        let mut arguments = (1..).zip(raw);
        // Bound: each pass takes one or two arguments.
        while let Some((position, argument)) = arguments.next() {
            let bytes = argument.as_bytes();
            if !bytes.starts_with(b"-") || bytes == b"-" || argument == END_OF_OPTIONS {
                return Err(ArgumentsError::UnexpectedArgument { position });
            }
            // reason: `equals` is the position of a byte of `bytes`, so one past it is a length.
            let (name, inline) = match bytes.iter().position(|&byte| byte == b'=') {
                Some(equals) => (bytes.get(..equals), bytes.get(equals.saturating_add(1)..)),
                None => (Some(bytes), None),
            };
            let slot = name.and_then(|name| options.slot(name));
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
        let abi = match options.abi.map(OsStr::as_bytes) {
            Some(b"softfp") => Abi::Softfp,
            Some(b"hard") => Abi::Hard,
            Some(_) => return Err(ArgumentsError::InvalidAbi),
            None => return Err(ArgumentsError::MissingOption { name: "--abi" }),
        };
        let cc = match options.cc {
            Some(cc) => cc,
            None => OsStr::new(DEFAULT_COMPILER),
        };
        Ok(Self {
            abi,
            archive: required(options.archive, "--archive")?,
            cc,
            evidence: required(options.evidence, "--evidence")?,
            include: required(options.include, "--include")?,
        })
    }
}

/// What the command line asks for, across all modes.
#[derive(Debug, Clone, PartialEq, Eq)]
enum CommandMode<'raw> {
    /// Compare a candidate budget table against a recorded baseline.
    CheckBudget(budget::CheckArguments<'raw>),
    /// Verify `timing::wipe_stack` depths and MSP headroom on a Cortex-M33 ELF image.
    CheckWipeStack(wipe_stack::CheckWipeStackArguments<'raw>),
    /// Index an ELF image's symbols, callsites and stack bounds for the QEMU plugin.
    IndexElf(budget::IndexArguments<'raw>),
    /// Link and report the retained signing closures.
    Measure(Arguments<'raw>),
    /// Summarize raw QEMU transcripts into a canonical budget table.
    SummarizeBudget(budget::SummarizeArguments<'raw>),
}

impl<'raw> CommandMode<'raw> {
    /// Parses the command line into one mode.
    fn parse(raw: &'raw [OsString]) -> Result<Self, ArgumentsError> {
        let Some((first, rest)) = raw.split_first() else {
            return Arguments::parse(raw).map(Self::Measure);
        };
        match first.as_bytes() {
            b"index-elf" => budget::IndexArguments::parse(rest).map(Self::IndexElf),
            b"summarize-budget" => {
                budget::SummarizeArguments::parse(rest).map(Self::SummarizeBudget)
            }
            b"check-budget" => budget::CheckArguments::parse(rest).map(Self::CheckBudget),
            b"check-wipe-stack" => {
                wipe_stack::CheckWipeStackArguments::parse(rest).map(Self::CheckWipeStack)
            }
            _ => Arguments::parse(raw).map(Self::Measure),
        }
    }
}

/// Reasons a command line is rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ArgumentsError {
    /// An option is given twice.
    DuplicateOption {
        /// One-based position of the second one.
        position: usize,
    },
    /// The value of `--abi` is neither `softfp` nor `hard`.
    InvalidAbi,
    /// The value of `--entry` is not a valid `program=path` pair.
    InvalidEntry {
        /// One-based position of the option.
        position: usize,
    },
    /// The value of `--stack-ceiling` is not a nonzero byte count.
    InvalidStackCeiling {
        /// One-based position of the option.
        position: usize,
    },
    /// A required option is not given.
    MissingOption {
        /// The option.
        name: &'static str,
    },
    /// An option is the last argument, or the next argument is an option.
    MissingValue {
        /// One-based position of the option.
        position: usize,
    },
    /// An argument is not an option, and the program takes no other argument.
    UnexpectedArgument {
        /// One-based position of the argument.
        position: usize,
    },
    /// An argument starts with `-` and is not an option of the program.
    UnknownOption {
        /// One-based position of the argument.
        position: usize,
    },
}

/// What the measurement takes from the process.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Process<'process> {
    /// The identifier of the process, which names its work directory.
    id: u32,
    /// The working directory: the checkout root, against which relative paths resolve.
    root: &'process Path,
    /// The value of `PATH`, when it is set.
    search_path: Option<&'process OsStr>,
    /// The directory of temporary files.
    temporary: &'process Path,
}

/// A file or directory that the measurement reads or writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Location {
    /// The archive that `--archive` names.
    Archive,
    /// The recorded baseline budget TSV file.
    BaselineBudget,
    /// The generated callsite relocation index file.
    CallsitesFile,
    /// The newly measured candidate budget TSV file.
    CandidateBudget,
    /// A file in the work directory that receives the output of a program.
    CommandOutput,
    /// The compiler, or a tool in its directory.
    Compiler,
    /// The ELF image inspected by `index-elf`.
    ElfImage,
    /// The directory that `--evidence` names.
    Evidence,
    /// A retained evidence file.
    EvidenceFile,
    /// The header of the C interface in the include directory.
    Header,
    /// A linked image in the work directory.
    Image,
    /// The directory that `--include` names.
    Include,
    /// The `libgcc` archive that the compiler names.
    Libgcc,
    /// The linker that the compiler names.
    Linker,
    /// A linker map in the work directory.
    LinkerMap,
    /// The `objdump` tool invoked by `check-wipe-stack`.
    Objdump,
    /// The output directory of `index-elf`.
    OutputDirectory,
    /// The `readelf` tool inspected by `index-elf`.
    Readelf,
    /// The consumer of the base closure.
    RetainedConsumer,
    /// The consumer of the signing closures.
    SigningClosures,
    /// The directory of the consumers.
    SourceDirectory,
    /// The support code of the freestanding target.
    Support,
    /// The generated symbol range index file.
    SymbolsFile,
    /// The manifest of this package.
    ToolManifest,
    /// A source file of this package.
    ToolSource,
    /// The source directory of this package.
    ToolSources,
    /// A raw QEMU transcript file.
    Transcript,
    /// The work directory.
    WorkDirectory,
    /// The working directory of the process.
    WorkingDirectory,
}

impl fmt::Display for Location {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::Archive => f.write_str("the archive"),
            Self::BaselineBudget => f.write_str("the baseline budget"),
            Self::CallsitesFile => f.write_str("the callsites index"),
            Self::CandidateBudget => f.write_str("the candidate budget"),
            Self::CommandOutput => f.write_str("the captured output of a program"),
            Self::Compiler => f.write_str("the compiler"),
            Self::ElfImage => f.write_str("the ELF image"),
            Self::Evidence => f.write_str("the evidence directory"),
            Self::EvidenceFile => f.write_str("an evidence file"),
            Self::Header => write!(f, "the header of the include directory"),
            Self::Image => f.write_str("a linked image"),
            Self::Include => f.write_str("the include directory"),
            Self::Libgcc => f.write_str("libgcc"),
            Self::Linker => f.write_str("the linker"),
            Self::LinkerMap => f.write_str("a linker map"),
            Self::Objdump => f.write_str("objdump"),
            Self::OutputDirectory => f.write_str("the output directory"),
            Self::Readelf => f.write_str("readelf"),
            Self::RetainedConsumer => {
                write!(f, "{SOURCE_DIRECTORY}/{}", closure::RETAINED_CONSUMER)
            }
            Self::SigningClosures => {
                write!(f, "{SOURCE_DIRECTORY}/{}", closure::SIGNING_CLOSURES)
            }
            Self::SourceDirectory => f.write_str(SOURCE_DIRECTORY),
            Self::Support => write!(f, "{SOURCE_DIRECTORY}/{}", closure::SUPPORT),
            Self::SymbolsFile => f.write_str("the symbols index"),
            Self::ToolManifest => write!(f, "{TOOL_DIRECTORY}/{TOOL_MANIFEST}"),
            Self::ToolSource => write!(f, "a source file of {TOOL_DIRECTORY}"),
            Self::ToolSources => write!(f, "{TOOL_DIRECTORY}/{TOOL_SOURCE}"),
            Self::Transcript => f.write_str("a transcript"),
            Self::WorkDirectory => f.write_str("the work directory"),
            Self::WorkingDirectory => f.write_str("the working directory"),
        }
    }
}

/// Reasons the measurement fails.
#[derive(Debug)]
enum RunError {
    /// An address or a size of a link exceeds the range of its integer.
    AddressOverflow,
    /// One or more candidate measurements exceeded the recorded budget or differed in calls.
    BudgetExceeded {
        /// Number of excesses or mismatches reported.
        count: usize,
    },
    /// A program exits with another code than 0.
    CommandExited {
        /// Python's `returncode` of the program.
        exit_code: i32,
        /// The programs run so far.
        commands: Json,
    },
    /// The compiler is not found.
    CompilerNotFound,
    /// A file or directory cannot be created.
    Create {
        /// What cannot be created.
        location: Location,
        /// The error of the system.
        source: io::Error,
    },
    /// Computing the SHA-256 digest of a file failed.
    Digest(Location),
    /// Two relocations share one callsite address.
    DuplicateCallsite(u32),
    /// A program prints no line where its first line is required.
    EmptyOutput,
    /// An ELF image has no defined function symbols to index.
    EmptySymbols,
    /// The inputs of an output section leave a gap or overlap.
    InputAddressMismatch {
        /// The address that the next input must start at.
        expected: u64,
        /// The address that it starts at.
        found: u64,
    },
    /// The command line is rejected.
    InvalidArguments(ArgumentsError),
    /// A serialized budget TSV file is malformed.
    InvalidBudget {
        /// Which budget file failed to parse.
        location: Location,
        /// One-based line number, or 0 for a whole-file invariant.
        line: usize,
    },
    /// `readelf` output has an unparseable symbol or relocation row.
    InvalidReadelfOutput {
        /// One-based line number.
        line: usize,
    },
    /// A raw QEMU transcript is malformed or incomplete.
    InvalidTranscript {
        /// One-based line number, or 0 for an incomplete transcript.
        line: usize,
    },
    /// An ELF image does not define valid `__stack_limit` and `__stack_top` bounds.
    MissingStackBounds,
    /// The work directory of every name tried exists.
    MissingWorkDirectory,
    /// The report nests deeper than its writer allows.
    NestingTooDeep,
    /// An image has no allocated section.
    NoAllocatedSection(Image),
    /// A Cortex-M33 ELF image contains no `timing::wipe_stack` call sites.
    NoWipeStackSites,
    /// A path is not UTF-8 text.
    NonUtf8Path(Location),
    /// `objdump` exited with a non-zero status.
    ObjdumpExited {
        /// Exit code or negated signal.
        exit_code: i32,
    },
    /// `objdump` was not found.
    ObjdumpNotFound,
    /// The report cannot be written to standard output.
    Output(io::Error),
    /// A file or directory cannot be read.
    Read {
        /// What cannot be read.
        location: Location,
        /// The error of the system.
        source: io::Error,
    },
    /// `readelf` exited with a non-zero status.
    ReadelfExited {
        /// Exit code or negated signal.
        exit_code: i32,
    },
    /// `readelf` was not found.
    ReadelfNotFound,
    /// The work directory cannot be removed.
    Remove(io::Error),
    /// A path cannot be resolved, most often because nothing is there.
    Resolve {
        /// What cannot be resolved.
        location: Location,
        /// The error of the system.
        source: io::Error,
    },
    /// The inputs of an output section do not reach its end.
    SectionEndMismatch {
        /// The end of the output section.
        expected: u64,
        /// The end of its last input.
        found: u64,
    },
    /// A program cannot be started or waited for.
    Spawn(io::Error),
    /// A text file or the output of a program is longer than the limit.
    TextTooLong(Location),
    /// An ELF index or budget table holds more entries than the limit.
    TooManyBudgetEntries(Location),
    /// The source directory of the package holds more files than the limit.
    TooManySources,
    /// An image refers to symbols that no input defines.
    UndefinedSymbols(Image),
    /// A program ended with neither an exit code nor a signal.
    UnknownStatus,
    /// One or more `timing::wipe_stack` checks failed.
    WipeStackMismatch {
        /// Number of failed checks reported.
        count: usize,
    },
    /// A file cannot be written.
    Write {
        /// What cannot be written.
        location: Location,
        /// The error of the system.
        source: io::Error,
    },
}

fn main() -> ExitCode {
    #[expect(clippy::disallowed_methods, reason = "main alone reads the command line")]
    let raw: Vec<OsString> = env::args_os().skip(1).collect();
    #[expect(clippy::disallowed_methods, reason = "main alone reads the working directory")]
    let root = env::current_dir();
    #[expect(clippy::disallowed_methods, reason = "main alone reads PATH")]
    let search_path = env::var_os("PATH");
    #[expect(clippy::disallowed_methods, reason = "main alone reads the temporary directory")]
    let temporary = env::temp_dir();
    #[expect(clippy::disallowed_methods, reason = "main alone reads the process identifier")]
    let id = process::id();
    #[expect(clippy::disallowed_methods, reason = "main alone opens standard output")]
    let mut output = BufWriter::new(io::stdout().lock());
    #[expect(clippy::disallowed_methods, reason = "main alone opens standard error")]
    let mut diagnostics = io::stderr().lock();
    let result = match root {
        Ok(root) => {
            let process = Process {
                id,
                root: &root,
                search_path: search_path.as_deref(),
                temporary: &temporary,
            };
            run(&raw, &process, &mut output)
        }
        Err(source) => Err(RunError::Resolve { location: Location::WorkingDirectory, source }),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => report(&failure, &mut diagnostics),
    }
}

/// Whether `argument` can be the value of an option: Python's `argparse` takes an argument that
/// starts with `-` and holds more than that for an option.
fn is_value(argument: &OsStr) -> bool {
    let bytes = argument.as_bytes();
    !bytes.starts_with(b"-") || bytes == b"-"
}

/// The path of the required option `name`, whose value is `value`.
fn required<'raw>(
    value: Option<&'raw OsStr>,
    name: &'static str,
) -> Result<&'raw Path, ArgumentsError> {
    value.map(Path::new).ok_or(ArgumentsError::MissingOption { name })
}

/// Measures what the command line `raw` names and writes the report to `output`.
fn run<W: Write>(raw: &[OsString], process: &Process<'_>, output: &mut W) -> Result<(), RunError> {
    match CommandMode::parse(raw).map_err(RunError::InvalidArguments)? {
        CommandMode::IndexElf(arguments) => budget::run_index_elf(&arguments, process, output),
        CommandMode::SummarizeBudget(arguments) => {
            budget::run_summarize(&arguments, process, output)
        }
        CommandMode::CheckBudget(arguments) => budget::run_check(&arguments, process, output),
        CommandMode::CheckWipeStack(arguments) => {
            wipe_stack::run_check(&arguments, process, output)
        }
        CommandMode::Measure(arguments) => run_measure(&arguments, process, output),
    }
}

/// Runs the default signing-closure measurement mode.
fn run_measure<W: Write>(
    arguments: &Arguments<'_>,
    process: &Process<'_>,
    output: &mut W,
) -> Result<(), RunError> {
    let found = path::which(arguments.cc, process.search_path, process.root)
        .ok_or(RunError::CompilerNotFound)?;
    let evidence = process.root.join(arguments.evidence);
    fs::create_dir_all(&evidence)
        .map_err(|source| RunError::Create { location: Location::Evidence, source })?;
    let consumers = resolve(&process.root.join(SOURCE_DIRECTORY), Location::SourceDirectory)?;
    let consumer_files = [
        (closure::SIGNING_CLOSURES, Location::SigningClosures),
        (closure::RETAINED_CONSUMER, Location::RetainedConsumer),
        (closure::SUPPORT, Location::Support),
    ];
    for (name, location) in consumer_files {
        let _: PathBuf = resolve(&consumers.join(name), location)?;
    }
    let tool_sources = tool_sources(process.root, MAX_TOOL_SOURCES)?;
    let inputs = Inputs {
        abi: arguments.abi,
        archive: resolve(&process.root.join(arguments.archive), Location::Archive)?,
        compiler: resolve(&process.root.join(found), Location::Compiler)?,
        evidence: resolve(&evidence, Location::Evidence)?,
        include: resolve(&process.root.join(arguments.include), Location::Include)?,
        root: process.root.to_path_buf(),
        source: consumers,
        tool_sources: &tool_sources,
    };
    let work = work_directory(process.temporary, process.id, WORK_ATTEMPTS)?;
    let measured = measure_in(&work, &inputs);
    let removed = remove_work_directory(&work);
    let report = measured?;
    removed?;
    let mut encoded = Vec::new();
    json::write_document(&mut encoded, &report)?;
    publish(&encoded, output)
}

/// Runs the measurement in the work directory `work` and returns the report.
fn measure_in(work: &Path, inputs: &Inputs<'_>) -> Result<Json, RunError> {
    let work_text = path::normalized(&closure::path_text(work, Location::WorkDirectory)?);
    let mut shell = Shell::new(work, work_text);
    closure::measure(&mut shell, inputs)
}

/// `path`, which `location` names, with every symbolic link followed.
fn resolve(path: &Path, location: Location) -> Result<PathBuf, RunError> {
    path.canonicalize().map_err(|source| RunError::Resolve { location, source })
}

/// The source files of this package under `root`, each with its path from `root`: the manifest,
/// then the files of the source directory in byte order of their names, of which there are at
/// most `limit`.
fn tool_sources(root: &Path, limit: usize) -> Result<Vec<(String, PathBuf)>, RunError> {
    let package = root.join(TOOL_DIRECTORY);
    let mut sources = Vec::new();
    let manifest = resolve(&package.join(TOOL_MANIFEST), Location::ToolManifest)?;
    sources.push((format!("{TOOL_DIRECTORY}/{TOOL_MANIFEST}"), manifest));
    let directory = package.join(TOOL_SOURCE);
    let mut names = Vec::new();
    let entries = fs::read_dir(&directory).map_err(list_error)?;
    // reason: one entry past the limit shows that there are too many; at usize::MAX the listing
    // ends first.
    for entry in entries.take(limit.saturating_add(1)) {
        let entry = entry.map_err(list_error)?;
        if !entry.file_type().map_err(list_error)?.is_dir() {
            names.push(closure::path_text(Path::new(&entry.file_name()), Location::ToolSource)?);
        }
    }
    if names.len() > limit {
        return Err(RunError::TooManySources);
    }
    names.sort_unstable();
    for name in names {
        let path = directory.join(&name);
        sources.push((format!("{TOOL_DIRECTORY}/{TOOL_SOURCE}/{name}"), path));
    }
    Ok(sources)
}

/// The error of listing the source directory of the package.
const fn list_error(source: io::Error) -> RunError {
    RunError::Read { location: Location::ToolSources, source }
}

/// A new work directory in `temporary`, named for the process `id` and one of `attempts` numbers,
/// that only its owner may use.
fn work_directory(temporary: &Path, id: u32, attempts: u32) -> Result<PathBuf, RunError> {
    let mut builder = DirBuilder::new();
    let _: &mut DirBuilder = builder.mode(WORK_MODE);
    for attempt in 0..attempts {
        let path = temporary.join(format!("{WORK_PREFIX}{id}-{attempt}"));
        match builder.create(&path) {
            Ok(()) => return Ok(path),
            Err(failure) if failure.kind() == io::ErrorKind::AlreadyExists => {}
            Err(source) => {
                return Err(RunError::Create { location: Location::WorkDirectory, source });
            }
        }
    }
    Err(RunError::MissingWorkDirectory)
}

/// Removes the work directory `work` and everything in it.
fn remove_work_directory(work: &Path) -> Result<(), RunError> {
    fs::remove_dir_all(work).map_err(RunError::Remove)
}

/// Writes the encoded report to `output` and flushes it.
fn publish<W: Write>(encoded: &[u8], output: &mut W) -> Result<(), RunError> {
    output.write_all(encoded).map_err(RunError::Output)?;
    output.flush().map_err(RunError::Output)
}

/// Describes `failure` on `diagnostics` and returns the exit code for it.
fn report<W: Write>(failure: &RunError, diagnostics: &mut W) -> ExitCode {
    // reason: standard error is the last channel; a failed write has nowhere to be reported.
    describe(failure, diagnostics).unwrap_or(());
    if matches!(
        failure,
        RunError::CompilerNotFound
            | RunError::InvalidArguments(_)
            | RunError::ObjdumpNotFound
            | RunError::ReadelfNotFound
    ) {
        ExitCode::from(EXIT_USAGE)
    } else if let RunError::CommandExited { exit_code, commands: _ } = failure {
        let status = exit_code.checked_rem_euclid(EXIT_CODE_COUNT).unwrap_or(0);
        ExitCode::from(u8::try_from(status).unwrap_or(EXIT_FAILURE))
    } else {
        ExitCode::FAILURE
    }
}

/// Writes the command history when present and describes `failure` on `diagnostics`.
#[expect(clippy::too_many_lines, reason = "one match describes every RunError variant")]
fn describe<W: Write>(failure: &RunError, diagnostics: &mut W) -> io::Result<()> {
    if let RunError::CommandExited { exit_code: _, commands } = failure {
        // reason: a failed history write does not replace the original diagnostic.
        json::write_document(diagnostics, commands).unwrap_or(());
    }
    write!(diagnostics, "measure: ")?;
    match failure {
        RunError::AddressOverflow => {
            writeln!(diagnostics, "an address or a size does not fit its integer")
        }
        RunError::BudgetExceeded { count } => {
            writeln!(diagnostics, "budget exceeded ({count} excesses)")
        }
        RunError::CommandExited { exit_code, commands: _ } => {
            writeln!(diagnostics, "a program exited with {exit_code}")
        }
        RunError::CompilerNotFound => writeln!(diagnostics, "GNU Arm compiler not found"),
        RunError::Create { location, source } => {
            writeln!(diagnostics, "cannot create {location}: {source}")
        }
        RunError::Digest(location) => writeln!(diagnostics, "cannot digest {location}"),
        RunError::DuplicateCallsite(address) => {
            writeln!(diagnostics, "repeated callsite relocation at {address:#x}")
        }
        RunError::EmptyOutput => writeln!(diagnostics, "a program printed no line"),
        RunError::EmptySymbols => writeln!(diagnostics, "ELF image has no function symbols"),
        RunError::InputAddressMismatch { expected, found } => {
            writeln!(
                diagnostics,
                "unreconciled or overlapping input at {found:#x}, expected {expected:#x}"
            )
        }
        RunError::InvalidArguments(source) => {
            write!(diagnostics, "{USAGE}: ")?;
            match source {
                ArgumentsError::DuplicateOption { position } => {
                    writeln!(diagnostics, "argument {position} repeats an option")
                }
                ArgumentsError::InvalidAbi => writeln!(diagnostics, "--abi is softfp or hard"),
                ArgumentsError::InvalidEntry { position } => {
                    writeln!(diagnostics, "argument {position} must be program=path")
                }
                ArgumentsError::InvalidStackCeiling { position } => {
                    writeln!(diagnostics, "argument {position} must be a nonzero byte count")
                }
                ArgumentsError::MissingOption { name } => {
                    writeln!(diagnostics, "{name} is required")
                }
                ArgumentsError::MissingValue { position } => {
                    writeln!(diagnostics, "argument {position} needs a value")
                }
                ArgumentsError::UnexpectedArgument { position } => {
                    writeln!(diagnostics, "argument {position} is not an option")
                }
                ArgumentsError::UnknownOption { position } => {
                    writeln!(diagnostics, "argument {position} is an unknown option")
                }
            }
        }
        RunError::InvalidBudget { location, line } => {
            writeln!(diagnostics, "{location} is malformed at line {line}")
        }
        RunError::InvalidReadelfOutput { line } => {
            writeln!(diagnostics, "readelf output is malformed at line {line}")
        }
        RunError::InvalidTranscript { line } => {
            writeln!(diagnostics, "transcript is malformed at line {line}")
        }
        RunError::MissingStackBounds => {
            writeln!(diagnostics, "ELF image does not define valid __stack_limit and __stack_top")
        }
        RunError::MissingWorkDirectory => {
            writeln!(diagnostics, "every name of a work directory is taken")
        }
        RunError::NestingTooDeep => writeln!(diagnostics, "the report nests too deep"),
        RunError::NoAllocatedSection(image) => {
            writeln!(diagnostics, "{image}: no allocated section")
        }
        RunError::NoWipeStackSites => {
            writeln!(diagnostics, "ELF image contains no timing::wipe_stack call sites")
        }
        RunError::NonUtf8Path(location) => {
            writeln!(diagnostics, "the path of {location} is not UTF-8")
        }
        RunError::ObjdumpExited { exit_code } => {
            writeln!(diagnostics, "objdump exited with {exit_code}")
        }
        RunError::ObjdumpNotFound => writeln!(diagnostics, "objdump not found"),
        RunError::Output(source) => {
            writeln!(diagnostics, "cannot write to standard output: {source}")
        }
        RunError::Read { location, source } => {
            writeln!(diagnostics, "cannot read {location}: {source}")
        }
        RunError::ReadelfExited { exit_code } => {
            writeln!(diagnostics, "readelf exited with {exit_code}")
        }
        RunError::ReadelfNotFound => writeln!(diagnostics, "readelf not found"),
        RunError::Remove(source) => {
            writeln!(diagnostics, "cannot remove the work directory: {source}")
        }
        RunError::Resolve { location, source } => {
            writeln!(diagnostics, "cannot resolve {location}: {source}")
        }
        RunError::SectionEndMismatch { expected, found } => {
            writeln!(
                diagnostics,
                "unreconciled allocated tail at {found:#x}, expected {expected:#x}"
            )
        }
        RunError::Spawn(source) => writeln!(diagnostics, "cannot run a program: {source}"),
        RunError::TextTooLong(location) => writeln!(diagnostics, "{location} is too long"),
        RunError::TooManyBudgetEntries(location) => {
            writeln!(diagnostics, "{location} exceeds the entry limit")
        }
        RunError::TooManySources => {
            writeln!(diagnostics, "{TOOL_DIRECTORY} holds over {MAX_TOOL_SOURCES} sources")
        }
        RunError::UndefinedSymbols(image) => writeln!(diagnostics, "{image}: undefined symbols"),
        RunError::UnknownStatus => {
            writeln!(diagnostics, "a program ended without an exit code or a signal")
        }
        RunError::WipeStackMismatch { count } => {
            writeln!(diagnostics, "wipe-stack verification failed ({count} failures)")
        }
        RunError::Write { location, source } => {
            writeln!(diagnostics, "cannot write {location}: {source}")
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs::OpenOptions;

    use allocators::CountingSystem;

    use super::*;

    /// Creates or truncates `path` and writes `bytes` for test fixtures.
    fn write_fixture(path: &Path, bytes: &[u8]) {
        let mut file =
            OpenOptions::new().write(true).create(true).truncate(true).open(path).unwrap();
        file.write_all(bytes).unwrap();
    }

    /// The checkout root, from the directory of this package, in which its tests run.
    const CHECKOUT_ROOT: &str = "../../..";

    /// The command line `arguments` as the process receives it.
    fn command_line(arguments: &[&str]) -> Vec<OsString> {
        arguments.iter().map(OsString::from).collect()
    }

    /// The reason the command line `arguments` is rejected, or `None` when it is accepted.
    fn rejection(arguments: &[&str]) -> Option<ArgumentsError> {
        Arguments::parse(&command_line(arguments)).err()
    }

    #[test]
    fn parse_reads_every_option_in_both_forms() {
        let raw = command_line(&[
            "--abi=hard",
            "--archive",
            "a.a",
            "--include=inc",
            "--evidence",
            "-",
            "--cc",
            "gcc",
        ]);
        let arguments = Arguments::parse(&raw).unwrap();
        assert_eq!(arguments.abi, Abi::Hard);
        assert_eq!(arguments.archive, Path::new("a.a"));
        assert_eq!(arguments.include, Path::new("inc"));
        assert_eq!(arguments.evidence, Path::new("-"));
        assert_eq!(arguments.cc, OsStr::new("gcc"));
    }

    #[test]
    fn parse_defaults_the_compiler() {
        let raw = command_line(&[
            "--abi",
            "softfp",
            "--archive",
            "a",
            "--include",
            "i",
            "--evidence",
            "e",
        ]);
        let arguments = Arguments::parse(&raw).unwrap();
        assert_eq!(arguments.abi, Abi::Softfp);
        assert_eq!(arguments.cc, OsStr::new(DEFAULT_COMPILER));
    }

    #[test]
    fn parse_rejects_each_malformed_command_line() {
        let cases: [(&[&str], ArgumentsError); 7] = [
            (&["--abi", "arm"], ArgumentsError::InvalidAbi),
            (&["--archive", "a"], ArgumentsError::MissingOption { name: "--abi" }),
            (&["--abi", "hard"], ArgumentsError::MissingOption { name: "--archive" }),
            (&["--abi", "hard", "--abi", "hard"], ArgumentsError::DuplicateOption { position: 3 }),
            (&["--archive", "--abi"], ArgumentsError::MissingValue { position: 1 }),
            (&["--abi", "hard", "extra"], ArgumentsError::UnexpectedArgument { position: 3 }),
            (&["--ab", "hard"], ArgumentsError::UnknownOption { position: 1 }),
        ];
        for (arguments, expected) in cases {
            assert_eq!(rejection(arguments), Some(expected), "{arguments:?}");
        }
        assert_eq!(rejection(&["--"]), Some(ArgumentsError::UnexpectedArgument { position: 1 }));
        assert_eq!(rejection(&["--cc"]), Some(ArgumentsError::MissingValue { position: 1 }));
    }

    /// Runs the program on `arguments` from `root`, and returns its result and its output.
    fn run_with(arguments: &[&str], root: &Path) -> (Result<(), RunError>, Vec<u8>) {
        let process = Process {
            id: 1,
            root,
            search_path: Some(OsStr::new("/nonexistent")),
            temporary: Path::new("/tmp"),
        };
        let mut output: Vec<u8> = Vec::new();
        let result = run(&command_line(arguments), &process, &mut output);
        (result, output)
    }

    #[test]
    fn run_rejects_an_invalid_command_line() {
        let (result, output) = run_with(&["--abi", "hard"], Path::new("/"));
        assert_eq!(output, b"");
        assert!(matches!(
            result,
            Err(RunError::InvalidArguments(ArgumentsError::MissingOption { name: "--archive" }))
        ));
    }

    #[test]
    fn run_requires_the_compiler() {
        let arguments = ["--abi", "hard", "--archive", "a", "--include", "i", "--evidence", "e"];
        let (result, output) = run_with(&arguments, Path::new("/"));
        assert!(matches!(result, Err(RunError::CompilerNotFound)));
        assert_eq!(output, b"");
    }

    #[test]
    fn run_requires_the_consumers_in_the_root() {
        let evidence = "/tmp/measure-test-run-evidence";
        let arguments = [
            "--cc",
            "/bin/sh",
            "--abi",
            "hard",
            "--archive",
            "a",
            "--include",
            "i",
            "--evidence",
            evidence,
        ];
        let (result, _) = run_with(&arguments, Path::new("/"));
        assert!(matches!(
            result,
            Err(RunError::Resolve { location: Location::SourceDirectory, source: _ })
        ));
        fs::remove_dir(evidence).unwrap();
    }

    #[test]
    fn run_reports_an_evidence_directory_that_cannot_be_created() {
        let arguments = [
            "--cc",
            "/bin/sh",
            "--abi",
            "hard",
            "--archive",
            "a",
            "--include",
            "i",
            "--evidence",
            "/dev/null/e",
        ];
        let (result, _) = run_with(&arguments, Path::new("/"));
        assert!(matches!(
            result,
            Err(RunError::Create { location: Location::Evidence, source: _ })
        ));
    }

    #[test]
    fn tool_sources_lists_the_manifest_and_then_the_sources_in_order() {
        let sources = tool_sources(Path::new(CHECKOUT_ROOT), MAX_TOOL_SOURCES).unwrap();
        let names: Vec<&str> = sources.iter().map(|source| source.0.as_str()).collect();
        assert_eq!(
            names,
            [
                "tools/release/measure/Cargo.toml",
                "tools/release/measure/src/budget.rs",
                "tools/release/measure/src/closure.rs",
                "tools/release/measure/src/command.rs",
                "tools/release/measure/src/json.rs",
                "tools/release/measure/src/link_map.rs",
                "tools/release/measure/src/main.rs",
                "tools/release/measure/src/path.rs",
                "tools/release/measure/src/text.rs",
                "tools/release/measure/src/wipe_stack.rs",
            ]
        );
    }

    #[test]
    fn tool_sources_rejects_more_sources_than_the_limit() {
        let exact = tool_sources(Path::new(CHECKOUT_ROOT), 9);
        assert_eq!(exact.unwrap().len(), 10);
        let result = tool_sources(Path::new(CHECKOUT_ROOT), 8);
        assert!(matches!(result, Err(RunError::TooManySources)));
    }

    #[test]
    fn tool_sources_names_a_missing_manifest() {
        let result = tool_sources(Path::new("/"), MAX_TOOL_SOURCES);
        assert!(matches!(
            result,
            Err(RunError::Resolve { location: Location::ToolManifest, source: _ })
        ));
    }

    #[test]
    fn work_directory_takes_the_next_free_name_and_is_removed() {
        let temporary = Path::new("/tmp/measure-test-work");
        fs::create_dir_all(temporary.join("metal-signing-closures-7-0")).unwrap();
        let work = work_directory(temporary, 7, 2).unwrap();
        assert_eq!(work, temporary.join("metal-signing-closures-7-1"));
        assert!(matches!(work_directory(temporary, 7, 2), Err(RunError::MissingWorkDirectory)));
        remove_work_directory(&work).unwrap();
        assert!(matches!(remove_work_directory(&work), Err(RunError::Remove(_))));
        fs::remove_dir_all(temporary).unwrap();
    }

    #[test]
    fn work_directory_reports_a_temporary_directory_that_does_not_exist() {
        let result = work_directory(Path::new("/nonexistent"), 7, 1);
        assert!(matches!(
            result,
            Err(RunError::Create { location: Location::WorkDirectory, source: _ })
        ));
    }

    #[test]
    fn publish_reports_output_that_cannot_be_written() {
        let mut storage = [0_u8; 2];
        let mut output: &mut [u8] = &mut storage;
        assert!(matches!(publish(b"{}\n", &mut output), Err(RunError::Output(_))));
    }

    #[test]
    fn exit_code_passes_on_the_status_of_a_failed_program() {
        let exited =
            RunError::CommandExited { exit_code: 3_i32, commands: Json::Array(Vec::new()) };
        assert_eq!(report(&exited, &mut io::sink()), ExitCode::from(3));
        let signalled =
            RunError::CommandExited { exit_code: -9_i32, commands: Json::Array(Vec::new()) };
        assert_eq!(report(&signalled, &mut io::sink()), ExitCode::from(247));
        assert_eq!(
            report(&RunError::CompilerNotFound, &mut io::sink()),
            ExitCode::from(EXIT_USAGE)
        );
        assert_eq!(report(&RunError::AddressOverflow, &mut io::sink()), ExitCode::FAILURE);
    }

    #[test]
    fn report_describes_the_failure_and_its_source() {
        let mut diagnostics: Vec<u8> = Vec::new();
        let failure =
            RunError::Read { location: Location::LinkerMap, source: io::Error::other("gone") };
        assert_eq!(report(&failure, &mut diagnostics), ExitCode::from(EXIT_FAILURE));
        assert_eq!(diagnostics, b"measure: cannot read a linker map: gone\n");
    }

    #[test]
    fn run_summarizes_and_checks_budget_files() {
        let work = Path::new("/tmp/measure-test-budget-e2e");
        fs::create_dir_all(work).unwrap();
        let transcript_a = work.join("a.transcript");
        let transcript_b = work.join("b.transcript");
        let baseline = work.join("baseline.tsv");
        let candidate = work.join("candidate.tsv");
        write_fixture(
            &transcript_a,
            b"call\t1\tbittensor_metal_version\nreturn\t1\t10\t8\ntotal\t100\n",
        );
        write_fixture(
            &transcript_b,
            b"call\t1\tbittensor_metal_version\nreturn\t1\t20\t8\ntotal\t120\n",
        );

        let (result, output) = run_with(
            &["summarize-budget", "--entry", &format!("hard/kat_full={}", transcript_a.display())],
            work,
        );
        result.unwrap();
        write_fixture(&baseline, &output);

        let (same_result, same_output) = run_with(
            &[
                "check-budget",
                "--baseline",
                baseline.to_str().unwrap(),
                "--candidate",
                baseline.to_str().unwrap(),
            ],
            work,
        );
        same_result.unwrap();
        assert_eq!(
            String::from_utf8(same_output).unwrap(),
            "budget: 1 programs compared, 0 excesses\n"
        );

        let (cand_result, cand_output) = run_with(
            &["summarize-budget", "--entry", &format!("hard/kat_full={}", transcript_b.display())],
            work,
        );
        cand_result.unwrap();
        write_fixture(&candidate, &cand_output);

        let (fail_result, fail_output) = run_with(
            &[
                "check-budget",
                "--baseline",
                baseline.to_str().unwrap(),
                "--candidate",
                candidate.to_str().unwrap(),
            ],
            work,
        );
        assert!(matches!(fail_result, Err(RunError::BudgetExceeded { count: 1 })));
        let text = String::from_utf8(fail_output).unwrap();
        assert!(text.contains("hard/kat_full: total instructions 120 > 100"));
        assert!(text.contains("budget: 1 programs compared, 1 excesses"));
        fs::remove_dir_all(work).unwrap();
    }

    #[global_allocator]
    static HEAP: CountingSystem = CountingSystem;
}
