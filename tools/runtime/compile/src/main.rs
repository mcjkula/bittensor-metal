//! Compiles the Metadata V16 file named on the command line into the generated Subtensor
//! interface of its runtime, in the directory named after it: the C header
//! `bittensor_metal_<spec_name>.h` and the packages `interface/`, `c/` and `link_root/`.

#![forbid(unsafe_code)]

use core::fmt;
use std::backtrace::Backtrace;
use std::env;
use std::ffi::OsString;
use std::fs::{self, DirBuilder, File};
use std::io::{self, Read as _, Write};
use std::panic::{self, PanicHookInfo};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use metadata::decode::census::{self, SizeError};
use metadata::decode::header::HeaderError;
use metadata::decode::open::Metadata;
use metadata::decode::{DecodeError, FixedSizeError, OpenError, QueryError};
use metadata::schema::SchemaError;
use metadata::value::WalkError;
use runtime_compiler::admission::{self, AdmissionError};
use runtime_compiler::growth::GrowError;
use runtime_compiler::header::collision::CollisionError;
use runtime_compiler::header::{self, LowerError, render};
use runtime_compiler::model::analysis::MaximumError;
use runtime_compiler::model::construction::ConstructionError;
use runtime_compiler::model::{self, DeriveError, ModelError};
use runtime_compiler::names::{NameError, RustNameError};
use runtime_compiler::rust::{self, RenderError};

/// Exit code when the command line is rejected.
const EXIT_USAGE: u8 = 2;

/// The most bytes of metadata the compiler reads: 64 times the pinned metadata's.
const MAX_METADATA_BYTES: u64 = 1 << 24;

/// Reasons the program fails.
#[derive(Debug)]
enum RunError {
    /// The model fails admission; the inner error says why.
    Admit(AdmissionError),
    /// The model of the metadata cannot be derived; the inner error says why.
    Derive(DeriveError),
    /// The command line does not name a metadata file and a directory.
    InvalidArguments {
        /// Number of arguments given.
        count: usize,
    },
    /// The output path has no directory name to stage beside.
    InvalidOutputPath,
    /// The C target cannot be lowered; the inner error says why.
    Lower(LowerError),
    /// The metadata holds more than [`MAX_METADATA_BYTES`] bytes.
    MetadataTooLarge,
    /// The metadata cannot be opened; the inner error says why.
    Open(OpenError),
    /// The output path already exists as a non-empty directory or non-directory.
    OutputAlreadyExists,
    /// The metadata file cannot be read.
    Read(io::Error),
    /// The C header cannot be rendered.
    RenderHeader(fmt::Error),
    /// The Rust packages cannot be rendered; the inner error says why.
    RenderRust(RenderError),
    /// The metadata's workspace cannot be sized; the inner error says why.
    Size(SizeError),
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
    match run(&raw) {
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

/// Compiles the metadata file `raw` names first into the directory it names second, creating
/// the directory where it does not exist.
fn run(raw: &[OsString]) -> Result<(), RunError> {
    let [metadata_path, directory] = raw else {
        return Err(RunError::InvalidArguments { count: raw.len() });
    };
    let bytes = read_metadata(Path::new(metadata_path))?;
    let mut workspace = vec![0; census::workspace_len(&bytes).map_err(RunError::Size)?];
    let metadata = Metadata::init(&bytes, &mut workspace).map_err(RunError::Open)?;
    let model = model::derive(&metadata).map_err(RunError::Derive)?;
    let admitted = admission::admit(&model).map_err(RunError::Admit)?;
    let target = header::lower(admitted.model()).map_err(RunError::Lower)?;
    let mut header_text = String::new();
    render::header(&mut header_text, &target).map_err(RunError::RenderHeader)?;
    let interface = rust::lower(admitted, &target, &metadata).map_err(RunError::RenderRust)?;
    let files = rust::render(&interface, &target).map_err(RunError::RenderRust)?;
    let directory = Path::new(directory);
    let header_name = format!("{}.h", target.runtime_name.file_stem);
    publish(directory, &header_name, &header_text, &files)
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

/// Normalizes `directory` by removing trailing separators and returns `(target, staging)`.
fn publication_paths(directory: &Path) -> Result<(PathBuf, PathBuf), RunError> {
    let Some(name) = directory.file_name() else { return Err(RunError::InvalidOutputPath) };
    let mut staging_name = OsString::from(name);
    staging_name.push(".tmp");
    match directory.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => {
            Ok((parent.join(name), parent.join(staging_name)))
        }
        Some(_) | None => Ok((PathBuf::from(name), PathBuf::from(staging_name))),
    }
}

/// Stages generated files in a sibling `.tmp` directory and atomically publishes it at `directory`.
///
/// An absent `directory` or an existing empty `directory` is replaced cleanly. An existing
/// non-empty directory or non-directory is preserved untouched and rejected with
/// [`RunError::OutputAlreadyExists`]. Any failure while writing discards the staging directory.
fn stage_and_publish<F: FnOnce(&Path) -> Result<(), RunError>>(
    directory: &Path,
    populate: F,
) -> Result<(), RunError> {
    let (target, staging) = publication_paths(directory)?;
    if let Some(parent) = target.parent()
        && !parent.as_os_str().is_empty()
    {
        DirBuilder::new().recursive(true).create(parent).map_err(RunError::Write)?;
    }
    let mut guard = StagingDir::create(staging)?;
    populate(&guard.path)?;
    match fs::remove_dir(&target) {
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
    match fs::rename(&guard.path, &target) {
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

/// Creates a new file inside a staging directory and writes `bytes` into it.
fn write_new_file(path: &Path, bytes: &[u8]) -> Result<(), RunError> {
    let mut file = File::create_new(path).map_err(RunError::Write)?;
    file.write_all(bytes).map_err(RunError::Write)
}

/// Writes the C header and rendered Rust package files into a staged directory and publishes it.
fn publish(
    directory: &Path,
    header_name: &str,
    header_text: &str,
    files: &[rust::File],
) -> Result<(), RunError> {
    stage_and_publish(directory, |staging| {
        write_new_file(&staging.join(header_name), header_text.as_bytes())?;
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
    })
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

/// Describes `failure` on `diagnostics` and returns the exit code for it.
fn report<W: Write>(failure: &RunError, diagnostics: &mut W) -> ExitCode {
    // reason: standard error is the last channel; a failed write has nowhere to be reported.
    describe(failure, diagnostics).unwrap_or(());
    if matches!(failure, RunError::InvalidArguments { count: _ } | RunError::InvalidOutputPath) {
        ExitCode::from(EXIT_USAGE)
    } else {
        ExitCode::FAILURE
    }
}

/// Writes the diagnostic for `failure`.
fn describe<W: Write>(failure: &RunError, diagnostics: &mut W) -> io::Result<()> {
    write!(diagnostics, "runtime_compile: ")?;
    match failure {
        RunError::Admit(source) => describe_admission(source, diagnostics),
        RunError::Derive(source) => describe_derive(*source, diagnostics),
        RunError::InvalidArguments { count } => writeln!(
            diagnostics,
            "usage: runtime_compile <metadata.scale> <output directory> (given {count} arguments)"
        ),
        RunError::InvalidOutputPath => {
            writeln!(diagnostics, "output path must name a directory")
        }
        RunError::Lower(source) => describe_lower(source, diagnostics),
        RunError::MetadataTooLarge => {
            writeln!(diagnostics, "the metadata holds more than {MAX_METADATA_BYTES} bytes")
        }
        RunError::Open(OpenError::InvalidHeader(source))
        | RunError::Size(SizeError::InvalidHeader(source)) => {
            write!(diagnostics, "{}: metadata header is invalid: ", metadata_operation(failure))?;
            match source {
                HeaderError::InvalidMagic => {
                    writeln!(diagnostics, "metadata does not open with the magic `meta`")
                }
                HeaderError::UnexpectedEnd => {
                    writeln!(diagnostics, "metadata ends before its version")
                }
                HeaderError::UnsupportedVersion { version } => {
                    writeln!(diagnostics, "metadata version {version} is unsupported")
                }
            }
        }
        RunError::Open(OpenError::MalformedMetadata(source))
        | RunError::Size(SizeError::MalformedMetadata(source)) => {
            write!(diagnostics, "{}: metadata is malformed: ", metadata_operation(failure))?;
            match source {
                DecodeError::Malformed => writeln!(diagnostics, "metadata is malformed"),
                DecodeError::UnknownStorageEntryType { index } => {
                    writeln!(diagnostics, "storage entry type {index} is unknown")
                }
                DecodeError::UnknownStorageHasher { index } => {
                    writeln!(diagnostics, "storage hasher {index} is unknown")
                }
                DecodeError::UnknownTypeDef { index } => {
                    writeln!(diagnostics, "type definition kind {index} is unknown")
                }
            }
        }
        RunError::Open(OpenError::InsufficientWorkspace) => writeln!(
            diagnostics,
            "cannot open the metadata: workspace is too short for the metadata"
        ),
        RunError::OutputAlreadyExists => {
            writeln!(diagnostics, "cannot write the interface: output directory already exists")
        }
        RunError::Read(source) => writeln!(diagnostics, "cannot read the metadata: {source}"),
        RunError::RenderHeader(source) => {
            writeln!(diagnostics, "cannot render the C header: {source}")
        }
        RunError::RenderRust(render) => describe_render(render, diagnostics),
        RunError::Write(source) => writeln!(diagnostics, "cannot write the interface: {source}"),
    }
}

/// Writes the diagnostic for an admission failure.
fn describe_admission<W: Write>(failure: &AdmissionError, diagnostics: &mut W) -> io::Result<()> {
    let (message, detail) = admission_parts(failure);
    match detail {
        Some(detail) => {
            writeln!(diagnostics, "the model of the metadata fails admission: {message}: {detail}")
        }
        None => writeln!(diagnostics, "the model of the metadata fails admission: {message}"),
    }
}

/// Human-readable description and optional inner error detail for an admission failure.
const fn admission_parts(failure: &AdmissionError) -> (&'static str, Option<&'static str>) {
    match *failure {
        AdmissionError::CallParameterCountMismatch { operation: _ } => {
            ("call parameter count differs from pallet call", None)
        }
        AdmissionError::CallParameterMismatch { operation: _, parameter: _ } => {
            ("call parameter differs from pallet call", None)
        }
        AdmissionError::DuplicateExtrinsic { operation: _ } => {
            ("model has more than one extrinsic operation", None)
        }
        AdmissionError::DuplicateFieldName { ty: _ } => ("field names collide", None),
        AdmissionError::DuplicateTypeId { ty: _ } => ("source TypeId is duplicated", None),
        AdmissionError::DuplicateVariantIndex { ty: _, index: _ } => {
            ("variant tag is duplicated", None)
        }
        AdmissionError::DuplicateVariantName { ty: _ } => ("variant name is duplicated", None),
        AdmissionError::HasherCountMismatch { operation: _ } => {
            ("hashers and parameters differ", None)
        }
        AdmissionError::InvalidBitSequence { ty: _, source } => {
            ("bit sequence format is malformed", Some(query_message(source)))
        }
        AdmissionError::InvalidExtensionParameters { operation: _ } => {
            ("extension must have two metadata values", None)
        }
        AdmissionError::InvalidExtrinsicParameters { operation: _ } => {
            ("extrinsic must have three parameters", None)
        }
        AdmissionError::InvalidFieldNaming { ty: _ } => {
            ("field names mix named and unnamed fields", None)
        }
        AdmissionError::InvalidOuterCall { ty: _ } => {
            ("extrinsic outer call is not a variant", None)
        }
        AdmissionError::InvalidPalletCall { pallet: _ } => ("pallet call is not a variant", None),
        AdmissionError::InvalidPalletVariant { pallet: _ } => {
            ("outer call payload is not a single unnamed pallet call", None)
        }
        AdmissionError::InvalidSignedEncoding(_) => ("signed encoding is invalid", None),
        AdmissionError::InvalidVersionImplicit { operation: _, source } => {
            ("version extension implicit value is not u32", Some(schema_message(source)))
        }
        AdmissionError::InvalidVersionValue { operation: _, source } => {
            ("version extension value is not unit", Some(walk_message(source)))
        }
        AdmissionError::MalformedConstant { operation: _, source } => {
            ("constant is malformed or has trailing bytes", Some(walk_message(source)))
        }
        AdmissionError::MalformedCustomValue { operation: _, source } => {
            ("custom value is malformed or has trailing bytes", Some(walk_message(source)))
        }
        AdmissionError::MalformedType { ty: _, source } => {
            ("type fields or variants are malformed", Some(model_message(source)))
        }
        AdmissionError::MissingOuterCall { ty: _ } => {
            ("extrinsic outer call TypeId is absent", None)
        }
        AdmissionError::OuterCallMismatch { ty: _ } => {
            ("extrinsic call parameter differs from outer call TypeId", None)
        }
        AdmissionError::UnknownCall { indices: _ } => {
            ("call index is absent from pallet call", None)
        }
        AdmissionError::UnknownPallet { pallet: _ } => {
            ("call pallet is absent from outer call", None)
        }
        AdmissionError::UnknownType { ty: _ } => ("type index is outside the types", None),
        AdmissionError::UnsupportedExtrinsicVersion => ("extrinsic lacks supported version4", None),
    }
}

/// Writes the diagnostic for a model derivation failure.
fn describe_derive<W: Write>(failure: DeriveError, diagnostics: &mut W) -> io::Result<()> {
    write!(diagnostics, "cannot derive the model of the metadata: ")?;
    match failure {
        DeriveError::Construction(source) => match source {
            ConstructionError::Encoding(_) => {
                writeln!(diagnostics, "the operations of the metadata have an invalid encoding")
            }
            ConstructionError::Growth(grow) => {
                writeln!(
                    diagnostics,
                    "the operations collection did not grow: {}",
                    grow_message(grow)
                )
            }
            ConstructionError::Malformed => {
                writeln!(diagnostics, "the operations of the metadata are malformed")
            }
            ConstructionError::MissingOuterCall => {
                writeln!(diagnostics, "the metadata has no outer call type")
            }
            ConstructionError::Query(query) => {
                writeln!(diagnostics, "an operation lookup failed: {}", query_message(query))
            }
            ConstructionError::UnsupportedExtrinsicVersion => {
                writeln!(diagnostics, "the extrinsic does not support version 4")
            }
            ConstructionError::Value(walk) => {
                writeln!(
                    diagnostics,
                    "a constant or custom value is invalid: {}",
                    walk_message(walk)
                )
            }
        },
        DeriveError::Growth(grow) => {
            writeln!(diagnostics, "a collection of the model did not grow: {}", grow_message(grow))
        }
        DeriveError::Malformed => writeln!(diagnostics, "the metadata has no model"),
        DeriveError::Maximum(source) => {
            writeln!(diagnostics, "a largest encoded size is unknown: {}", maximum_message(source))
        }
        DeriveError::Model(source) => {
            writeln!(diagnostics, "a walk over the types failed: {}", model_message(source))
        }
        DeriveError::Query(source) => {
            writeln!(
                diagnostics,
                "the metadata does not answer a lookup: {}",
                query_message(source)
            )
        }
    }
}

/// Writes the diagnostic for a C target lowering failure.
fn describe_lower<W: Write>(failure: &LowerError, diagnostics: &mut W) -> io::Result<()> {
    write!(diagnostics, "cannot lower the C target: ")?;
    match failure {
        LowerError::Collision(CollisionError::Growth(grow)) => {
            writeln!(diagnostics, "the generated C names are not checked: {}", grow_message(*grow))
        }
        LowerError::Collision(CollisionError::NestingTooDeep) => {
            writeln!(diagnostics, "the generated C names nest deeper than allowed")
        }
        LowerError::DuplicateName => {
            writeln!(diagnostics, "two generated C declarations take one name")
        }
        LowerError::DuplicateType { first, second } => writeln!(
            diagnostics,
            "types {} and {} take one generated C type name",
            first.get(),
            second.get()
        ),
        LowerError::Growth(grow) => {
            writeln!(
                diagnostics,
                "a collection of the C target did not grow: {}",
                grow_message(*grow)
            )
        }
        LowerError::Malformed => {
            writeln!(diagnostics, "the model holds a definition C has no form for")
        }
        LowerError::Name(source) => {
            writeln!(diagnostics, "a generated C name is not derived: {}", name_message(*source))
        }
        LowerError::NestingTooDeep => {
            writeln!(diagnostics, "fields nest deeper than the metadata allows")
        }
        LowerError::RustName(source) => match source.as_ref() {
            RustNameError::Growth(grow) => {
                writeln!(diagnostics, "the C type names did not grow: {}", grow_message(*grow))
            }
            RustNameError::Pathless => writeln!(diagnostics, "a named C type has an empty path"),
            RustNameError::UnresolvableCollision { first, second } => {
                writeln!(
                    diagnostics,
                    "two generated C type names collide: `{first}` and `{second}`"
                )
            }
        },
        LowerError::SizeOverflow => {
            writeln!(diagnostics, "an encoded size or array length overflows")
        }
    }
}

/// Writes the diagnostic for a Rust package rendering failure.
fn describe_render<W: Write>(render: &RenderError, diagnostics: &mut W) -> io::Result<()> {
    write!(diagnostics, "cannot render the Rust packages: ")?;
    match render {
        RenderError::Growth(grow) => {
            writeln!(
                diagnostics,
                "a collection of the Rust target did not grow: {}",
                grow_message(*grow)
            )
        }
        RenderError::ImportCollision => {
            writeln!(diagnostics, "an import cannot be told apart from a name")
        }
        RenderError::Keyword { name } => {
            writeln!(diagnostics, "the derived name `{name}` is reserved")
        }
        RenderError::Malformed => {
            writeln!(diagnostics, "the model holds a definition Rust has no form for")
        }
        RenderError::Model(source) => {
            writeln!(
                diagnostics,
                "a question about the model has no answer: {}",
                model_message(*source)
            )
        }
        RenderError::Registry(source) => match source {
            FixedSizeError::Malformed => {
                writeln!(diagnostics, "the registry records are malformed")
            }
            FixedSizeError::UnknownType => {
                writeln!(diagnostics, "the registry lacks a reachable type")
            }
            FixedSizeError::NestingTooDeep => {
                writeln!(diagnostics, "a registry type nests too deeply")
            }
        },
        RenderError::ModuleCollision { module } => {
            writeln!(diagnostics, "two items take the module `{module}`")
        }
        RenderError::Name(source) => {
            writeln!(diagnostics, "a generated Rust name is not derived: {}", name_message(*source))
        }
        RenderError::NestingTooDeep => {
            writeln!(diagnostics, "a value nests deeper than the metadata allows")
        }
        RenderError::RustName(RustNameError::Growth(grow)) => {
            writeln!(diagnostics, "the Rust type names did not grow: {}", grow_message(*grow))
        }
        RenderError::RustName(RustNameError::Pathless) => {
            writeln!(diagnostics, "a named Rust type has an empty path")
        }
        RenderError::RustName(RustNameError::UnresolvableCollision { first, second }) => {
            writeln!(diagnostics, "two generated Rust type names collide: `{first}` and `{second}`")
        }
        RenderError::SizeMismatch { source } => {
            writeln!(diagnostics, "the layout of {source} encodes to another size than its type")
        }
        RenderError::SizeOverflow => writeln!(diagnostics, "a size of the Rust target overflows"),
        RenderError::UnloweredExports { count, first } => {
            writeln!(
                diagnostics,
                "{count} header export(s) were not lowered, starting at `{first}`"
            )
        }
        RenderError::VariantNameCollision { name } => {
            writeln!(diagnostics, "the derived native name of `{name}` collides")
        }
    }
}

/// Human-readable description of a bounded growth failure.
const fn grow_message(failure: GrowError) -> &'static str {
    match failure {
        GrowError::LimitReached => "collection limit reached",
        GrowError::OutOfMemory => "out of memory",
    }
}

/// Human-readable description of a model walk failure.
const fn model_message(failure: ModelError) -> &'static str {
    match failure {
        ModelError::Growth(grow) => grow_message(grow),
        ModelError::Malformed => "model type or bytes are malformed",
        ModelError::NestingTooDeep => "type nesting exceeds the metadata limit",
    }
}

/// Human-readable description of a maximum-size analysis failure.
const fn maximum_message(failure: MaximumError) -> &'static str {
    match failure {
        MaximumError::Malformed => "type is malformed or compact wraps no integer",
        MaximumError::NestingTooDeep => "type nesting exceeds the budget",
        MaximumError::Overflow => "encoded size overflows 32 bits",
    }
}

/// Human-readable description of a derived identifier failure.
const fn name_message(failure: NameError) -> &'static str {
    match failure {
        NameError::Empty => "source holds no identifier characters",
        NameError::Growth(grow) => grow_message(grow),
    }
}

/// Human-readable description of a metadata lookup failure.
const fn query_message(failure: QueryError) -> &'static str {
    match failure {
        QueryError::Malformed => "metadata or workspace is malformed",
        QueryError::UnknownType => "type id names no registered type",
    }
}

/// Human-readable description of a schema check failure.
const fn schema_message(failure: SchemaError) -> &'static str {
    match failure {
        SchemaError::Malformed => "metadata is malformed",
        SchemaError::MetadataMismatch => "type does not match the expected schema",
        SchemaError::UnknownType => "type id names no registered type",
    }
}

/// Human-readable description of a value walk failure.
const fn walk_message(failure: WalkError) -> &'static str {
    match failure {
        WalkError::InvalidField => "compact wraps no compact-encodable integer",
        WalkError::Malformed => "value or metadata is malformed",
        WalkError::NestingTooDeep => "value nests deeper than the budget",
        WalkError::UnknownType => "type id names no registered type",
    }
}

/// The operation reporting a metadata header or decode failure.
const fn metadata_operation(failure: &RunError) -> &'static str {
    if matches!(failure, RunError::Open(_)) {
        "cannot open the metadata"
    } else {
        "cannot size the workspace of the metadata"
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
    use std::process;

    use allocators::{AllocationCounts, CountingSystem};
    use metadata::registry::TypeId;

    use super::*;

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

    /// Builds a minimal rendered file list with `prefix` contents.
    fn sample_files(prefix: &str) -> Vec<rust::File> {
        vec![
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
    fn a_command_line_without_a_file_and_a_directory_is_a_usage_error() {
        let failure = run(&[]).unwrap_err();
        assert!(matches!(failure, RunError::InvalidArguments { count: 0 }));
        let mut diagnostics = Vec::new();
        assert_eq!(report(&failure, &mut diagnostics), ExitCode::from(EXIT_USAGE));
        assert_eq!(
            String::from_utf8(diagnostics).unwrap(),
            "runtime_compile: usage: runtime_compile <metadata.scale> <output directory> (given 0 arguments)\n"
        );
    }

    #[test]
    fn report_describes_an_extrinsic_outer_call_that_is_not_a_variant() {
        let failure = RunError::Admit(AdmissionError::InvalidOuterCall { ty: TypeId::new(0) });
        let mut diagnostics = Vec::new();
        assert_eq!(report(&failure, &mut diagnostics), ExitCode::FAILURE);
        assert_eq!(
            diagnostics,
            b"runtime_compile: the model of the metadata fails admission: extrinsic outer call is not a variant\n"
        );
    }

    #[test]
    fn report_describes_wrapped_workspace_errors() {
        let mut diagnostics = Vec::new();
        let failure = RunError::Derive(DeriveError::Growth(GrowError::OutOfMemory));
        assert_eq!(report(&failure, &mut diagnostics), ExitCode::FAILURE);
        assert_eq!(
            String::from_utf8(diagnostics).unwrap(),
            "runtime_compile: cannot derive the model of the metadata: a collection of the model did not grow: out of memory\n"
        );

        let mut collision_diagnostics = Vec::new();
        let collision =
            RunError::RenderRust(RenderError::RustName(RustNameError::UnresolvableCollision {
                first: String::from("a::Foo"),
                second: String::from("b::Foo"),
            }));
        assert_eq!(report(&collision, &mut collision_diagnostics), ExitCode::FAILURE);
        assert_eq!(
            String::from_utf8(collision_diagnostics).unwrap(),
            "runtime_compile: cannot render the Rust packages: two generated Rust type names collide: `a::Foo` and `b::Foo`\n"
        );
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
    fn generation_publication_preserves_an_existing_generation() {
        let scratch = Scratch::new("preserves-existing");
        let output = scratch.path("output");
        let staging = scratch.path("output.tmp");
        publish(&output, "runtime.h", "old-h", &sample_files("old")).unwrap();
        let failure = publish(&output, "runtime.h", "new-h", &sample_files("new")).unwrap_err();
        assert!(matches!(failure, RunError::OutputAlreadyExists));
        assert_eq!(read_text(&output.join("runtime.h")), "old-h");
        assert_eq!(read_text(&output.join("interface/src/lib.rs")), "old-interface");
        assert_eq!(read_text(&output.join("c/src/lib.rs")), "old-c");
        assert_eq!(read_text(&output.join("link_root/src/lib.rs")), "old-link");
        assert!(!staging.exists());
    }

    #[test]
    fn failed_publication_discards_every_partial_generation() {
        let scratch = Scratch::new("discards-partial");
        let output = scratch.path("output");
        let staging = scratch.path("output.tmp");
        let names = ["runtime.h", "interface/src/lib.rs", "c/src/lib.rs", "link_root/src/lib.rs"];
        for fail_at in 0..names.len() {
            let failure = stage_and_publish(&output, |dir| {
                for (index, relative) in names.iter().enumerate() {
                    if index == fail_at {
                        return Err(RunError::Write(io::Error::other("injected write failure")));
                    }
                    let path = dir.join(relative);
                    if let Some(parent) = path.parent() {
                        DirBuilder::new()
                            .recursive(true)
                            .create(parent)
                            .map_err(RunError::Write)?;
                    }
                    write_new_file(&path, b"partial")?;
                }
                Ok(())
            })
            .unwrap_err();
            assert!(matches!(failure, RunError::Write(_)));
            assert!(!output.exists());
            assert!(!staging.exists());
        }
    }

    #[test]
    fn an_empty_output_directory_admits_one_complete_generation() {
        let scratch = Scratch::new("empty-dir");
        let output = scratch.path("output");
        let staging = scratch.path("output.tmp");
        DirBuilder::new().create(&output).unwrap();
        publish(&output, "runtime.h", "h", &sample_files("fresh")).unwrap();
        assert_eq!(read_text(&output.join("runtime.h")), "h");
        assert_eq!(read_text(&output.join("interface/src/lib.rs")), "fresh-interface");
        assert_eq!(read_text(&output.join("c/src/lib.rs")), "fresh-c");
        assert_eq!(read_text(&output.join("link_root/src/lib.rs")), "fresh-link");
        assert!(!staging.exists());
    }

    #[global_allocator]
    static HEAP: CountingSystem = CountingSystem;
}
