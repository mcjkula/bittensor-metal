//! Command-line argument parsing and dependency-path normalization for `bittensor-runtime-compile`.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use bittensor_runtime_compiler::rust::{DependencySource, EmitTarget};

/// Default relative path from `<output-dir>` to the repository's `core/` directory.
const DEFAULT_METAL_PATH: &str = "../../../../core";

/// Whether publication refuses an existing non-empty output directory or replaces it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ReplaceMode {
    /// Reject an existing non-empty output directory or file.
    Preserve,
    /// Replace an existing output directory or file (`--force`).
    Force,
}

/// Parsed command-line invocation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Command {
    /// Print CLI help and exit 0.
    Help,
    /// Compile one Metadata V16 file into an output directory.
    Compile(Box<CompileConfig>),
}

/// Validated arguments for one compilation run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CompileConfig {
    /// Input Metadata V16 `.scale` file.
    pub metadata_path: PathBuf,
    /// Output directory where generated files are published.
    pub output_dir: PathBuf,
    /// Artifact set (`All`, `RustOnly`, or `COnly`).
    pub target: EmitTarget,
    /// Core crate dependency coordinates already adjusted for one-level package nesting.
    pub dependencies: DependencySource,
    /// Optional C prefix stem override.
    pub prefix_override: Option<Vec<u8>>,
    /// Optional Rust base Cargo package name override.
    pub crate_name_override: Option<String>,
    /// Replacement behavior (`Preserve` or `Force`).
    pub replace: ReplaceMode,
}

/// Reasons command-line parsing rejected the invocation (all map to exit code 2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum UsageError {
    /// Conflicting flags were supplied together.
    ConflictingFlags {
        /// First flag.
        first: &'static str,
        /// Second flag.
        second: &'static str,
    },
    /// A flag value was empty.
    EmptyValue {
        /// Flag name.
        flag: &'static str,
    },
    /// Positional argument count was not 2 (`<metadata.scale> <output-dir>`).
    InvalidArgumentCount {
        /// Number of positional arguments provided.
        count: usize,
    },
    /// A flag required a following value that was omitted.
    MissingValue {
        /// Flag name.
        flag: &'static str,
    },
    /// A flag or value was not valid UTF-8.
    NonUtf8Flag,
    /// `--metal-rev` was passed without `--metal-git`.
    RevWithoutGit,
    /// An unrecognized flag was supplied.
    UnknownFlag {
        /// Unrecognized argument text.
        flag: String,
    },
}

/// Usage help text printed for `-h` / `--help`.
pub(crate) const HELP_TEXT: &str = "\
Usage: bittensor-runtime-compile [OPTIONS] <metadata.scale> <output-dir>

Compiles a Metadata V16 `.scale` file into standalone generated Rust (`interface/`)
and C (`bittensor_<stem>.h`, `c/`, `link_root/`) packages.

Options:
  -h, --help                Print this help text and exit
      --force               Atomically replace an existing non-empty output directory
      --prefix <name>       Override the C identifier stem prefix
      --crate-name <name>   Override the base Cargo package name
      --metal-path <dir>    Path to the Bittensor Metal `core/` directory (relative to <output-dir> or absolute)
      --metal-git <url>     Git repository URL for Bittensor Metal dependencies
      --metal-rev <rev>     Optional Git revision or tag (requires --metal-git)
      --rust-only           Emit only the standalone Rust `interface/` package
      --c-only              Emit only the C header, `c/`, and `link_root/` packages
";

/// Mutable accumulator populated while walking CLI arguments.
struct RawOptions {
    /// Positional arguments collected so far.
    positionals: Vec<OsString>,
    /// Whether `--force` was set.
    replace: ReplaceMode,
    /// Selected `--rust-only` / `--c-only` target override.
    target: Option<EmitTarget>,
    /// Optional `--prefix` value.
    prefix: Option<String>,
    /// Optional `--crate-name` value.
    crate_name: Option<String>,
    /// Optional `--metal-path` value.
    metal_path: Option<String>,
    /// Optional `--metal-git` value.
    metal_git: Option<String>,
    /// Optional `--metal-rev` value.
    metal_rev: Option<String>,
}

/// Parses raw OS command-line arguments (excluding `argv[0]`) into a [`Command`].
pub(crate) fn parse(raw: &[OsString]) -> Result<Command, UsageError> {
    let mut options = RawOptions {
        positionals: Vec::new(),
        replace: ReplaceMode::Preserve,
        target: None,
        prefix: None,
        crate_name: None,
        metal_path: None,
        metal_git: None,
        metal_rev: None,
    };
    let mut index: usize = 0;
    let mut end_of_flags = false;
    // Bound: `index` increases by 1 or 2 each iteration up to `raw.len()`.
    while let Some(argument) = raw.get(index) {
        index = index.saturating_add(1);
        if end_of_flags {
            options.positionals.push(argument.clone());
            continue;
        }
        let Some(text) = argument.to_str() else { return Err(UsageError::NonUtf8Flag) };
        if text == "--" {
            end_of_flags = true;
            continue;
        }
        if text == "-h" || text == "--help" {
            return Ok(Command::Help);
        }
        if text.starts_with('-') && text.len() > 1 {
            parse_flag(text, raw, &mut index, &mut options)?;
        } else {
            options.positionals.push(argument.clone());
        }
    }
    finalize(options)
}

/// Parses one flag token (and consumes its following value when required).
fn parse_flag(
    flag: &str,
    raw: &[OsString],
    index: &mut usize,
    options: &mut RawOptions,
) -> Result<(), UsageError> {
    match flag {
        "--force" => options.replace = ReplaceMode::Force,
        "--rust-only" => select_target(&mut options.target, EmitTarget::RustOnly)?,
        "--c-only" => select_target(&mut options.target, EmitTarget::COnly)?,
        "--prefix" => options.prefix = Some(take_value("--prefix", raw, index)?),
        "--crate-name" => options.crate_name = Some(take_value("--crate-name", raw, index)?),
        "--metal-path" => options.metal_path = Some(take_value("--metal-path", raw, index)?),
        "--metal-git" => options.metal_git = Some(take_value("--metal-git", raw, index)?),
        "--metal-rev" => options.metal_rev = Some(take_value("--metal-rev", raw, index)?),
        other => return Err(UsageError::UnknownFlag { flag: String::from(other) }),
    }
    Ok(())
}

/// Records `--rust-only` or `--c-only`, rejecting conflicting combinations.
const fn select_target(
    slot: &mut Option<EmitTarget>,
    chosen: EmitTarget,
) -> Result<(), UsageError> {
    match *slot {
        None => {
            *slot = Some(chosen);
            Ok(())
        }
        Some(existing) => {
            if matches!(
                (existing, chosen),
                (EmitTarget::RustOnly, EmitTarget::COnly)
                    | (EmitTarget::COnly, EmitTarget::RustOnly)
            ) {
                Err(UsageError::ConflictingFlags { first: "--rust-only", second: "--c-only" })
            } else {
                Ok(())
            }
        }
    }
}

/// Consumes one non-empty UTF-8 option value following `flag`.
fn take_value(
    flag: &'static str,
    raw: &[OsString],
    index: &mut usize,
) -> Result<String, UsageError> {
    let Some(next) = raw.get(*index) else { return Err(UsageError::MissingValue { flag }) };
    *index = index.saturating_add(1);
    let Some(text) = next.to_str() else { return Err(UsageError::NonUtf8Flag) };
    if text.is_empty() {
        return Err(UsageError::EmptyValue { flag });
    }
    Ok(String::from(text))
}

/// Validates cross-flag constraints and constructs the final [`Command::Compile`].
fn finalize(options: RawOptions) -> Result<Command, UsageError> {
    if options.metal_path.is_some() && options.metal_git.is_some() {
        return Err(UsageError::ConflictingFlags { first: "--metal-path", second: "--metal-git" });
    }
    if options.metal_rev.is_some() && options.metal_git.is_none() {
        return Err(UsageError::RevWithoutGit);
    }
    let [metadata_path, output_dir] = options.positionals.as_slice() else {
        return Err(UsageError::InvalidArgumentCount { count: options.positionals.len() });
    };
    let dependencies = match options.metal_git {
        Some(url) => DependencySource::Git { url, rev: options.metal_rev },
        None => {
            let raw_path = options.metal_path.as_deref().unwrap_or(DEFAULT_METAL_PATH);
            DependencySource::Path(adjust_package_core_path(raw_path))
        }
    };
    Ok(Command::Compile(Box::new(CompileConfig {
        metadata_path: PathBuf::from(metadata_path),
        output_dir: PathBuf::from(output_dir),
        target: options.target.unwrap_or(EmitTarget::All),
        dependencies,
        prefix_override: options.prefix.map(String::into_bytes),
        crate_name_override: options.crate_name,
        replace: options.replace,
    })))
}

/// Adjusts a `--metal-path` relative to `<output-dir>` for generated manifests living one level
/// deeper (`<output-dir>/{interface,c,link_root}/Cargo.toml`), leaving absolute paths unchanged.
pub(crate) fn adjust_package_core_path(raw: &str) -> String {
    let trimmed = trim_trailing_slashes(raw);
    if Path::new(trimmed).is_absolute() {
        return String::from(trimmed);
    }
    let stripped = trimmed.strip_prefix("./").unwrap_or(trimmed);
    if stripped.is_empty() || stripped == "." {
        String::from("..")
    } else {
        format!("../{stripped}")
    }
}

/// Removes trailing `/` separators unless the path is `"/"`.
fn trim_trailing_slashes(path: &str) -> &str {
    let trimmed = path.trim_end_matches('/');
    if trimmed.is_empty() && path.starts_with('/') { "/" } else { trimmed }
}
