//! Compiles the Metadata V16 file named on the command line into the generated Subtensor
//! interface of its runtime: the C header `bittensor_<stem>.h` and the standalone packages
//! `interface/`, `c/`, and `link_root/`.

#![forbid(unsafe_code)]

use std::backtrace::Backtrace;
use std::env;
use std::ffi::OsString;
use std::fs::{self, DirBuilder, File};
use std::io::{self, Read as _, Write};
use std::panic::{self, PanicHookInfo};
use std::path::{Path, PathBuf};
use std::process::{self, ExitCode};

use bittensor_metadata::decode::OpenError;
use bittensor_metadata::decode::census::{self, SizeError};
use bittensor_metadata::decode::open::Metadata;
use bittensor_runtime_compiler::admission::{self, AdmissionError};
use bittensor_runtime_compiler::model::{self, DeriveError};
use bittensor_runtime_compiler::rust::{self, EmitAllError, EmitOptions};

mod cli;
mod diagnostics;

use crate::cli::{Command, CompileConfig, ReplaceMode, UsageError};

/// The most bytes of metadata the compiler reads: 64 times the pinned metadata's.
pub(crate) const MAX_METADATA_BYTES: u64 = 1 << 24;

/// Reasons the program fails.
#[derive(Debug)]
pub(crate) enum RunError {
    /// The model fails admission; the inner error says why.
    Admit(AdmissionError),
    /// Every candidate sibling backup directory name already exists during `--force` replacement.
    BackupSlotExhausted,
    /// The model of the metadata cannot be derived; the inner error says why.
    Derive(DeriveError),
    /// Emitting generated artifacts failed; the inner error says why.
    Emit(EmitAllError),
    /// Invoking `rustfmt` on the generated Rust crates failed.
    Format(io::Error),
    /// `rustfmt` exited with a non-zero status on the generated Rust crates.
    FormatExit(Option<i32>),
    /// The output path has no directory name to stage beside.
    InvalidOutputPath,
    /// The metadata holds more than [`MAX_METADATA_BYTES`] bytes.
    MetadataTooLarge,
    /// The metadata cannot be opened; the inner error says why.
    Open(OpenError),
    /// The output path already exists as a non-empty directory or non-directory.
    OutputAlreadyExists,
    /// The metadata file cannot be read.
    Read(io::Error),
    /// The metadata's workspace cannot be sized; the inner error says why.
    Size(SizeError),
    /// The command line is invalid; the inner error says why.
    Usage(UsageError),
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
        reason = "main is the composition root: it alone opens standard output"
    )]
    let mut stdout = io::stdout().lock();
    match run(&raw, &mut stdout) {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            #[expect(
                clippy::disallowed_methods,
                reason = "main is the composition root: it alone opens standard error"
            )]
            let mut diagnostics = io::stderr().lock();
            diagnostics::report(&failure, &mut diagnostics)
        }
    }
}

/// Parses `raw` and either prints help to `output` or compiles the named Metadata V16 file.
fn run<W: Write>(raw: &[OsString], output: &mut W) -> Result<(), RunError> {
    let command = cli::parse(raw).map_err(RunError::Usage)?;
    match command {
        Command::Help => output.write_all(cli::HELP_TEXT.as_bytes()).map_err(RunError::Write),
        Command::Compile(config) => compile(&config),
    }
}

/// Executes one compilation from `config`.
fn compile(config: &CompileConfig) -> Result<(), RunError> {
    let bytes = read_metadata(&config.metadata_path)?;
    let mut workspace = vec![0; census::workspace_len(&bytes).map_err(RunError::Size)?];
    let metadata = Metadata::init(&bytes, &mut workspace).map_err(RunError::Open)?;
    let model = model::derive(&metadata).map_err(RunError::Derive)?;
    let admitted = admission::admit(&model).map_err(RunError::Admit)?;
    let options = EmitOptions {
        target: config.target,
        dependencies: config.dependencies.clone(),
        prefix_override: config.prefix_override.as_deref(),
        crate_name_override: config.crate_name_override.as_deref(),
    };
    let files = rust::emit(admitted, &options).map_err(RunError::Emit)?;
    stage_and_publish(&config.output_dir, config.replace, |staging| {
        write_files(staging, &files)?;
        format_crates(staging, &files)
    })
}

/// Removes a staging directory on drop unless [`Self::commit`] disarmed it.
#[clippy::has_significant_drop]
struct StagingDir {
    /// Path of the temporary staging directory.
    path: PathBuf,
    /// Whether the staging directory has been renamed into place.
    committed: bool,
}

impl StagingDir {
    /// Creates a new exclusive staging directory at `path`.
    fn create(path: PathBuf) -> Result<Self, RunError> {
        DirBuilder::new().create(&path).map_err(RunError::Write)?;
        Ok(Self { path, committed: false })
    }

    /// Marks the staging directory published so [`Drop`] leaves the target alone.
    const fn commit(&mut self) {
        self.committed = true;
    }
}

impl Drop for StagingDir {
    fn drop(&mut self) {
        if !self.committed {
            // reason: drop has no error return; cleanup after failure is best-effort.
            fs::remove_dir_all(&self.path).unwrap_or(());
        }
    }
}

/// Most sibling backup directory names attempted during `--force` replacement.
const MAX_BACKUP_ATTEMPTS: u32 = 1024;

/// Sibling publication paths derived from `directory`.
struct PublicationPaths {
    /// Normalized target output path.
    target: PathBuf,
    /// Sibling `.tmp` staging directory.
    staging: PathBuf,
}

/// Normalizes `directory` by removing trailing separators and returns `(target, staging)`.
fn publication_paths(directory: &Path) -> Result<PublicationPaths, RunError> {
    let Some(name) = directory.file_name() else { return Err(RunError::InvalidOutputPath) };
    let mut staging_name = OsString::from(name);
    staging_name.push(".tmp");
    match directory.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => {
            Ok(PublicationPaths { target: parent.join(name), staging: parent.join(staging_name) })
        }
        Some(_) | None => Ok(PublicationPaths {
            target: PathBuf::from(name),
            staging: PathBuf::from(staging_name),
        }),
    }
}

/// Stages generated files in a sibling `.tmp` directory and publishes it at `directory`.
///
/// Under [`ReplaceMode::Preserve`], an absent or empty `directory` is replaced cleanly and any
/// existing non-empty directory or file is preserved untouched and rejected with
/// [`RunError::OutputAlreadyExists`]. Under [`ReplaceMode::Force`], an existing output is moved
/// into a freshly created exclusive sibling backup directory, the staged directory is renamed
/// into `directory`, and only the backup created by this invocation is removed (rolling back if
/// the replacement rename fails). Note that the two-rename swap leaves a brief window where
/// `directory` does not exist.
fn stage_and_publish<F: FnOnce(&Path) -> Result<(), RunError>>(
    directory: &Path,
    replace: ReplaceMode,
    populate: F,
) -> Result<(), RunError> {
    let paths = publication_paths(directory)?;
    if let Some(parent) = paths.target.parent()
        && !parent.as_os_str().is_empty()
    {
        DirBuilder::new().recursive(true).create(parent).map_err(RunError::Write)?;
    }
    let mut guard = StagingDir::create(paths.staging)?;
    populate(&guard.path)?;
    match replace {
        ReplaceMode::Preserve => publish_preserve(&mut guard, &paths.target),
        ReplaceMode::Force => publish_force(&mut guard, &paths.target),
    }
}

/// Publishes `guard` into `target` only when `target` is absent or an empty directory.
fn publish_preserve(guard: &mut StagingDir, target: &Path) -> Result<(), RunError> {
    match fs::remove_dir(target) {
        Ok(()) => {}
        Err(failure) if failure.kind() == io::ErrorKind::NotFound => {}
        Err(failure)
            if matches!(
                failure.kind(),
                io::ErrorKind::DirectoryNotEmpty | io::ErrorKind::NotADirectory
            ) =>
        {
            return Err(RunError::OutputAlreadyExists);
        }
        Err(failure) => return Err(RunError::Write(failure)),
    }
    match fs::rename(&guard.path, target) {
        Ok(()) => {
            guard.commit();
            Ok(())
        }
        Err(failure)
            if matches!(
                failure.kind(),
                io::ErrorKind::DirectoryNotEmpty
                    | io::ErrorKind::AlreadyExists
                    | io::ErrorKind::NotADirectory
            ) =>
        {
            Err(RunError::OutputAlreadyExists)
        }
        Err(failure) => Err(RunError::Write(failure)),
    }
}

/// Replaces `target` with `guard`, moving any existing `target` into an exclusively reserved
/// sibling backup directory and deleting only that backup once the swap succeeds.
fn publish_force(guard: &mut StagingDir, target: &Path) -> Result<(), RunError> {
    if fs::rename(&guard.path, target).is_ok() {
        guard.commit();
        return Ok(());
    }
    let backup_dir = create_exclusive_backup_dir(target)?;
    let moved_previous = backup_dir.join("previous");
    if let Err(failure) = fs::rename(target, &moved_previous) {
        // reason: cleanup of an empty directory created by this invocation on rename failure.
        fs::remove_dir(&backup_dir).unwrap_or(());
        return Err(RunError::Write(failure));
    }
    match fs::rename(&guard.path, target) {
        Ok(()) => {
            guard.commit();
            fs::remove_dir_all(&backup_dir).map_err(RunError::Write)
        }
        Err(failure) => {
            if fs::rename(&moved_previous, target).is_ok() {
                // reason: best-effort cleanup of the empty backup directory after rollback.
                fs::remove_dir(&backup_dir).unwrap_or(());
            }
            Err(RunError::Write(failure))
        }
    }
}

/// Creates a brand-new sibling backup directory for `target` without touching any pre-existing path.
fn create_exclusive_backup_dir(target: &Path) -> Result<PathBuf, RunError> {
    let Some(name) = target.file_name() else { return Err(RunError::InvalidOutputPath) };
    let parent = target.parent();
    for attempt in 0..MAX_BACKUP_ATTEMPTS {
        let mut dir_name = OsString::from(name);
        dir_name.push(format!(".old.{attempt}"));
        let candidate = match parent {
            Some(dir) if !dir.as_os_str().is_empty() => dir.join(&dir_name),
            Some(_) | None => PathBuf::from(&dir_name),
        };
        match DirBuilder::new().create(&candidate) {
            Ok(()) => return Ok(candidate),
            Err(failure) if failure.kind() == io::ErrorKind::AlreadyExists => {}
            Err(failure) => return Err(RunError::Write(failure)),
        }
    }
    Err(RunError::BackupSlotExhausted)
}

/// Creates a new file inside a staging directory and writes `bytes` into it.
fn write_new_file(path: &Path, bytes: &[u8]) -> Result<(), RunError> {
    let mut file = File::create_new(path).map_err(RunError::Write)?;
    file.write_all(bytes).map_err(RunError::Write)
}

/// Writes `files` into `staging`.
fn write_files(staging: &Path, files: &[rust::File]) -> Result<(), RunError> {
    let mut path = PathBuf::new();
    let mut last_parent = PathBuf::new();
    for file in files {
        join_into(&mut path, staging, &file.path);
        if let Some(parent) = path.parent()
            && parent != last_parent.as_path()
        {
            DirBuilder::new().recursive(true).create(parent).map_err(RunError::Write)?;
            last_parent.clear();
            last_parent.push(parent);
        }
        write_new_file(&path, file.text.as_bytes())?;
    }
    Ok(())
}

/// Formats every generated Rust crate rooted under `staging` with `rustfmt`.
fn format_crates(staging: &Path, files: &[rust::File]) -> Result<(), RunError> {
    let mut roots = Vec::new();
    for file in files {
        if file.path.ends_with("/src/lib.rs") {
            roots.push(staging.join(&file.path));
        }
    }
    if roots.is_empty() {
        return Ok(());
    }
    let status = process::Command::new("rustfmt")
        .args([
            "--edition",
            "2024",
            "--config",
            "style_edition=2024,newline_style=Unix,use_small_heuristics=Max",
        ])
        .args(&roots)
        .status()
        .map_err(RunError::Format)?;
    if !status.success() {
        return Err(RunError::FormatExit(status.code()));
    }
    Ok(())
}

/// Replaces `buffer` with `directory` joined with `relative`, reusing its allocation.
fn join_into(buffer: &mut PathBuf, directory: &Path, relative: &str) {
    buffer.clear();
    buffer.push(directory);
    buffer.push(relative);
}

/// Returns the bytes of the metadata file at `path`, at most [`MAX_METADATA_BYTES`] of them.
fn read_metadata(path: &Path) -> Result<Vec<u8>, RunError> {
    let mut bytes = Vec::new();
    let file = File::open(path).map_err(RunError::Read)?;
    let read = file.take(MAX_METADATA_BYTES.saturating_add(1)).read_to_end(&mut bytes);
    let length = read.map_err(RunError::Read)?;
    match u64::try_from(length) {
        Ok(length) if length <= MAX_METADATA_BYTES => Ok(bytes),
        Ok(_) | Err(_) => Err(RunError::MetadataTooLarge),
    }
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
    use allocators::{AllocationCounts, CountingSystem};
    use bittensor_metadata::registry::TypeId;
    use bittensor_runtime_compiler::growth::GrowError;
    use bittensor_runtime_compiler::names::RustNameError;
    use bittensor_runtime_compiler::rust::{DependencySource, EmitTarget};

    use super::*;

    /// Writes `files` into a staged directory and publishes it at `directory`.
    fn publish(
        directory: &Path,
        replace: ReplaceMode,
        files: &[rust::File],
    ) -> Result<(), RunError> {
        stage_and_publish(directory, replace, |staging| write_files(staging, files))
    }

    /// A per-test temporary directory removed on drop.
    struct Scratch {
        /// Root directory unique to one test and process.
        directory: PathBuf,
    }

    impl Scratch {
        /// Creates a fresh empty directory for `name`.
        fn new(name: &str) -> Self {
            #[expect(
                clippy::disallowed_methods,
                reason = "the publication functions write files, so a test needs a directory"
            )]
            let base = env::temp_dir();
            #[expect(
                clippy::disallowed_methods,
                reason = "the process number keeps the files of two test runs apart"
            )]
            let pid = process::id();
            let directory = base.join(format!("runtime-compile-{pid}-{name}"));
            if let Err(failure) = fs::remove_dir_all(&directory) {
                assert_eq!(failure.kind(), io::ErrorKind::NotFound);
            }
            DirBuilder::new().recursive(true).create(&directory).unwrap();
            Self { directory }
        }

        /// Returns a path inside this scratch directory.
        fn path(&self, name: &str) -> PathBuf {
            self.directory.join(name)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            if let Err(failure) = fs::remove_dir_all(&self.directory) {
                assert_eq!(failure.kind(), io::ErrorKind::NotFound);
            }
        }
    }

    /// Reads a small generated text file under `MAX_METADATA_BYTES`.
    fn read_text(path: &Path) -> String {
        let mut text = String::new();
        let _: usize =
            File::open(path).unwrap().take(MAX_METADATA_BYTES).read_to_string(&mut text).unwrap();
        text
    }

    /// Converts string slices into `Vec<OsString>`.
    fn args(items: &[&str]) -> Vec<OsString> {
        items.iter().map(OsString::from).collect()
    }

    /// Builds a minimal rendered file list with `prefix` contents.
    fn sample_files(prefix: &str) -> Vec<rust::File> {
        vec![
            rust::File { path: String::from("runtime.h"), text: format!("{prefix}-h") },
            rust::File {
                path: String::from("interface/src/lib.rs"),
                text: format!("{prefix}-interface"),
            },
            rust::File { path: String::from("c/src/lib.rs"), text: format!("{prefix}-c") },
            rust::File {
                path: String::from("link_root/src/lib.rs"),
                text: format!("{prefix}-link"),
            },
        ]
    }

    #[test]
    fn help_prints_usage_and_succeeds() {
        for flag in ["-h", "--help"] {
            let mut output = Vec::new();
            run(&args(&[flag]), &mut output).unwrap();
            let text = String::from_utf8(output).unwrap();
            assert!(text.contains("--force"));
            assert!(text.contains("--rust-only"));
            assert!(text.contains("--c-only"));
            assert!(text.contains("--metal-path"));
            assert!(text.contains("--metal-git"));
            assert!(text.contains("--metal-rev"));
            assert!(text.contains("--prefix"));
            assert!(text.contains("--crate-name"));
        }
    }

    #[test]
    fn cli_parses_all_options_and_adjusts_relative_and_absolute_metal_paths() {
        let Command::Compile(relative) = cli::parse(&args(&[
            "--force",
            "--prefix",
            "mychain",
            "--crate-name",
            "bittensor-mychain",
            "--metal-path",
            "../../core",
            "--rust-only",
            "meta.scale",
            "out",
        ]))
        .unwrap() else {
            panic!("expected compile command");
        };
        assert_eq!(relative.replace, ReplaceMode::Force);
        assert_eq!(relative.target, EmitTarget::RustOnly);
        assert_eq!(relative.prefix_override.as_deref(), Some(b"mychain".as_slice()));
        assert_eq!(relative.crate_name_override.as_deref(), Some("bittensor-mychain"));
        assert_eq!(relative.dependencies, DependencySource::Path(String::from("../../../core")));

        let Command::Compile(absolute) = cli::parse(&args(&[
            "--metal-path",
            "/abs/repo/core/",
            "--c-only",
            "meta.scale",
            "out",
        ]))
        .unwrap() else {
            panic!("expected compile command");
        };
        assert_eq!(absolute.target, EmitTarget::COnly);
        assert_eq!(absolute.dependencies, DependencySource::Path(String::from("/abs/repo/core")));

        let Command::Compile(git) = cli::parse(&args(&[
            "--metal-git",
            "https://example.invalid/metal.git",
            "--metal-rev",
            "abc123",
            "meta.scale",
            "out",
        ]))
        .unwrap() else {
            panic!("expected compile command");
        };
        assert_eq!(git.target, EmitTarget::All);
        assert_eq!(
            git.dependencies,
            DependencySource::Git {
                url: String::from("https://example.invalid/metal.git"),
                rev: Some(String::from("abc123")),
            }
        );

        assert_eq!(cli::adjust_package_core_path("./core"), "../core");
        assert_eq!(cli::adjust_package_core_path("core"), "../core");
        assert_eq!(cli::adjust_package_core_path("/core/"), "/core");
    }

    #[test]
    fn cli_rejects_invalid_combinations_with_usage_exit_code() {
        let bad_cases: &[&[&str]] = &[
            &[],
            &["only-one"],
            &["a", "b", "c"],
            &["--rust-only", "--c-only", "a", "b"],
            &["--metal-path", "core", "--metal-git", "https://example.invalid/r.git", "a", "b"],
            &["--metal-rev", "deadbeef", "a", "b"],
            &["--prefix"],
            &["--prefix", "", "a", "b"],
            &["--crate-name", "", "a", "b"],
            &["--metal-path"],
            &["--unknown-flag", "a", "b"],
        ];
        for &case in bad_cases {
            let mut output = Vec::new();
            let failure = run(&args(case), &mut output).unwrap_err();
            assert!(matches!(failure, RunError::Usage(_)), "case={case:?} err={failure:?}");
            let mut diagnostics = Vec::new();
            assert_eq!(
                diagnostics::report(&failure, &mut diagnostics),
                ExitCode::from(diagnostics::EXIT_USAGE)
            );
            assert_ne!(diagnostics, b"");
        }
    }

    #[test]
    fn report_describes_admission_and_derive_errors() {
        let failure = RunError::Admit(AdmissionError::InvalidOuterCall { ty: TypeId::new(0) });
        let mut diagnostics = Vec::new();
        assert_eq!(diagnostics::report(&failure, &mut diagnostics), ExitCode::FAILURE);
        assert_eq!(
            diagnostics,
            b"runtime_compile: the model of the metadata fails admission: extrinsic outer call is not a variant\n"
        );

        let mut derive_diag = Vec::new();
        let derive_err = RunError::Derive(DeriveError::Growth(GrowError::OutOfMemory));
        assert_eq!(diagnostics::report(&derive_err, &mut derive_diag), ExitCode::FAILURE);
        assert_eq!(
            String::from_utf8(derive_diag).unwrap(),
            "runtime_compile: cannot derive the model of the metadata: a collection of the model did not grow: out of memory\n"
        );

        let mut collision_diag = Vec::new();
        let lower_err = RunError::Emit(EmitAllError::Lower(Box::new(
            bittensor_runtime_compiler::header::LowerError::RustName(Box::new(
                RustNameError::UnresolvableCollision {
                    first: String::from("a::Foo"),
                    second: String::from("b::Foo"),
                },
            )),
        )));
        assert_eq!(diagnostics::report(&lower_err, &mut collision_diag), ExitCode::FAILURE);
        assert!(String::from_utf8(collision_diag).unwrap().contains("`a::Foo` and `b::Foo`"));
    }

    #[test]
    fn join_into_replaces_the_path_buffer_in_place() {
        let mut buffer = PathBuf::new();
        join_into(&mut buffer, Path::new("/out"), "interface/src/lib.rs");
        let capacity = buffer.capacity();
        let before = CountingSystem::counts();
        join_into(&mut buffer, Path::new("/out"), "c/src/lib.rs");
        let after = CountingSystem::counts();
        assert_eq!(after.since(before), AllocationCounts::ZERO);
        assert_eq!(buffer, Path::new("/out/c/src/lib.rs"));
        assert_eq!(buffer.capacity(), capacity);
    }

    #[test]
    fn generation_publication_preserves_existing_without_force_and_replaces_with_force() {
        let scratch = Scratch::new("preserves-and-forces");
        let output = scratch.path("output");
        let staging = scratch.path("output.tmp");
        let unrelated_old = scratch.path("output.old");
        let unrelated_old_0 = scratch.path("output.old.0");
        DirBuilder::new().create(&unrelated_old).unwrap();
        write_new_file(&unrelated_old.join("keep.txt"), b"unrelated-data").unwrap();
        DirBuilder::new().create(&unrelated_old_0).unwrap();
        write_new_file(&unrelated_old_0.join("keep0.txt"), b"unrelated-data-0").unwrap();
        publish(&output, ReplaceMode::Preserve, &sample_files("old")).unwrap();
        let failure = publish(&output, ReplaceMode::Preserve, &sample_files("new")).unwrap_err();
        assert!(matches!(failure, RunError::OutputAlreadyExists));
        assert_eq!(read_text(&output.join("runtime.h")), "old-h");
        assert_eq!(read_text(&output.join("interface/src/lib.rs")), "old-interface");
        assert!(!staging.exists());

        publish(&output, ReplaceMode::Force, &sample_files("new")).unwrap();
        assert_eq!(read_text(&output.join("runtime.h")), "new-h");
        assert_eq!(read_text(&output.join("interface/src/lib.rs")), "new-interface");
        assert_eq!(read_text(&output.join("c/src/lib.rs")), "new-c");
        assert_eq!(read_text(&output.join("link_root/src/lib.rs")), "new-link");
        assert_eq!(read_text(&unrelated_old.join("keep.txt")), "unrelated-data");
        assert_eq!(read_text(&unrelated_old_0.join("keep0.txt")), "unrelated-data-0");
        assert!(!staging.exists());
        assert!(!scratch.path("output.old.1").exists());
    }

    #[test]
    fn failed_publication_discards_every_partial_generation_and_preserves_prior_on_force() {
        let scratch = Scratch::new("discards-partial");
        let output = scratch.path("output");
        let staging = scratch.path("output.tmp");
        publish(&output, ReplaceMode::Preserve, &sample_files("existing")).unwrap();
        let failure = stage_and_publish(&output, ReplaceMode::Force, |dir| {
            write_new_file(&dir.join("runtime.h"), b"partial")?;
            Err(RunError::Write(io::Error::other("injected staging failure")))
        })
        .unwrap_err();
        assert!(matches!(failure, RunError::Write(_)));
        assert_eq!(read_text(&output.join("runtime.h")), "existing-h");
        assert!(!staging.exists());
    }

    #[test]
    fn an_empty_output_directory_admits_one_complete_generation() {
        let scratch = Scratch::new("empty-dir");
        let output = scratch.path("output");
        let staging = scratch.path("output.tmp");
        DirBuilder::new().create(&output).unwrap();
        publish(&output, ReplaceMode::Preserve, &sample_files("fresh")).unwrap();
        assert_eq!(read_text(&output.join("runtime.h")), "fresh-h");
        assert_eq!(read_text(&output.join("interface/src/lib.rs")), "fresh-interface");
        assert_eq!(read_text(&output.join("c/src/lib.rs")), "fresh-c");
        assert_eq!(read_text(&output.join("link_root/src/lib.rs")), "fresh-link");
        assert!(!staging.exists());
    }

    #[global_allocator]
    static HEAP: CountingSystem = CountingSystem;
}
