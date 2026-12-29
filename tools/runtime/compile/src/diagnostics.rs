//! Error diagnostics and exit-code mapping for `bittensor-runtime-compile`.

use std::io::{self, Write};
use std::process::ExitCode;

use bittensor_metadata::decode::census::SizeError;
use bittensor_metadata::decode::header::HeaderError;
use bittensor_metadata::decode::{DecodeError, OpenError, QueryError};
use bittensor_metadata::schema::SchemaError;
use bittensor_metadata::value::WalkError;
use bittensor_runtime_compiler::admission::AdmissionError;
use bittensor_runtime_compiler::growth::GrowError;
use bittensor_runtime_compiler::header::LowerError;
use bittensor_runtime_compiler::header::collision::CollisionError;
use bittensor_runtime_compiler::model::analysis::MaximumError;
use bittensor_runtime_compiler::model::construction::ConstructionError;
use bittensor_runtime_compiler::model::{DeriveError, ModelError};
use bittensor_runtime_compiler::names::{NameError, RustNameError};
use bittensor_runtime_compiler::rust::EmitAllError;
use bittensor_runtime_compiler::{c_emit, rust_emit};

use crate::RunError;
use crate::cli::UsageError;

/// Exit code when the command line is rejected.
pub(crate) const EXIT_USAGE: u8 = 2;

/// Describes `failure` on `diagnostics` and returns the exit code for it.
pub(crate) fn report<W: Write>(failure: &RunError, diagnostics: &mut W) -> ExitCode {
    // reason: standard error is the last channel; a failed write has nowhere to be reported.
    describe(failure, diagnostics).unwrap_or(());
    if matches!(failure, RunError::Usage(_) | RunError::InvalidOutputPath) {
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
        RunError::BackupSlotExhausted => {
            writeln!(
                diagnostics,
                "cannot replace the output directory: no unused sibling backup directory is available"
            )
        }
        RunError::Derive(source) => describe_derive(*source, diagnostics),
        RunError::Emit(source) => describe_emit(source, diagnostics),
        RunError::Format(source) => {
            writeln!(diagnostics, "cannot invoke rustfmt on generated Rust crates: {source}")
        }
        RunError::FormatExit(Some(code)) => {
            writeln!(diagnostics, "rustfmt exited with status {code} on generated Rust crates")
        }
        RunError::FormatExit(None) => {
            writeln!(diagnostics, "rustfmt terminated by signal on generated Rust crates")
        }
        RunError::InvalidOutputPath => {
            writeln!(diagnostics, "output path must name a directory")
        }
        RunError::MetadataTooLarge => {
            writeln!(
                diagnostics,
                "the metadata holds more than {} bytes",
                crate::MAX_METADATA_BYTES
            )
        }
        RunError::Open(OpenError::InvalidHeader(source))
        | RunError::Size(SizeError::InvalidHeader(source)) => {
            describe_header_error(metadata_operation(failure), *source, diagnostics)
        }
        RunError::Open(OpenError::MalformedMetadata(source))
        | RunError::Size(SizeError::MalformedMetadata(source)) => {
            describe_decode_error(metadata_operation(failure), *source, diagnostics)
        }
        RunError::Open(OpenError::InsufficientWorkspace) => writeln!(
            diagnostics,
            "cannot open the metadata: workspace is too short for the metadata"
        ),
        RunError::OutputAlreadyExists => {
            writeln!(
                diagnostics,
                "cannot write the interface: output directory already exists (pass --force to replace)"
            )
        }
        RunError::Read(source) => writeln!(diagnostics, "cannot read the metadata: {source}"),
        RunError::Usage(source) => describe_usage(source, diagnostics),
        RunError::Write(source) => writeln!(diagnostics, "cannot write the interface: {source}"),
    }
}

/// Writes the diagnostic for an invalid metadata header.
fn describe_header_error<W: Write>(
    operation: &str,
    source: HeaderError,
    diagnostics: &mut W,
) -> io::Result<()> {
    write!(diagnostics, "{operation}: metadata header is invalid: ")?;
    match source {
        HeaderError::InvalidMagic => {
            writeln!(diagnostics, "metadata does not open with the magic `meta`")
        }
        HeaderError::UnexpectedEnd => writeln!(diagnostics, "metadata ends before its version"),
        HeaderError::UnsupportedVersion { version } => {
            writeln!(diagnostics, "metadata version {version} is unsupported")
        }
    }
}

/// Writes the diagnostic for a malformed metadata body.
fn describe_decode_error<W: Write>(
    operation: &str,
    source: DecodeError,
    diagnostics: &mut W,
) -> io::Result<()> {
    write!(diagnostics, "{operation}: metadata is malformed: ")?;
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

/// Writes the diagnostic for a CLI usage error.
fn describe_usage<W: Write>(failure: &UsageError, diagnostics: &mut W) -> io::Result<()> {
    match failure {
        UsageError::ConflictingFlags { first, second } => {
            writeln!(diagnostics, "cannot combine `{first}` and `{second}` (see --help)")
        }
        UsageError::EmptyValue { flag } => {
            writeln!(diagnostics, "`{flag}` requires a non-empty value (see --help)")
        }
        UsageError::InvalidArgumentCount { count } => writeln!(
            diagnostics,
            "usage: runtime_compile [OPTIONS] <metadata.scale> <output directory> (given {count} positional arguments)"
        ),
        UsageError::MissingValue { flag } => {
            writeln!(diagnostics, "`{flag}` requires a value (see --help)")
        }
        UsageError::NonUtf8Flag => {
            writeln!(diagnostics, "command-line option is not valid UTF-8")
        }
        UsageError::RevWithoutGit => {
            writeln!(diagnostics, "`--metal-rev` requires `--metal-git` (see --help)")
        }
        UsageError::UnknownFlag { flag } => {
            writeln!(diagnostics, "unknown option `{flag}` (see --help)")
        }
    }
}

/// Writes the diagnostic for an [`EmitAllError`].
fn describe_emit<W: Write>(failure: &EmitAllError, diagnostics: &mut W) -> io::Result<()> {
    match failure {
        EmitAllError::CEmit(source) => match source.as_ref() {
            c_emit::EmitError::Format(error) => {
                writeln!(diagnostics, "cannot format C package output: {error}")
            }
            c_emit::EmitError::Growth(grow) => {
                writeln!(diagnostics, "C package collection did not grow: {}", grow_message(*grow))
            }
            c_emit::EmitError::Malformed => {
                writeln!(diagnostics, "cannot emit C packages: model and header disagreed")
            }
            c_emit::EmitError::UnloweredExports { count, first } => writeln!(
                diagnostics,
                "{count} header export(s) were not lowered, starting at `{first}`"
            ),
        },
        EmitAllError::FormatHeader(source) => {
            writeln!(diagnostics, "cannot render the C header: {source}")
        }
        EmitAllError::Growth(grow) => {
            writeln!(diagnostics, "generated file list did not grow: {}", grow_message(*grow))
        }
        EmitAllError::Lower(source) => describe_lower(source, diagnostics),
        EmitAllError::Name(source) => {
            writeln!(diagnostics, "cannot derive runtime name: {}", name_message(*source))
        }
        EmitAllError::RustEmit(source) => match source.as_ref() {
            rust_emit::EmitError::Format(error) => {
                writeln!(diagnostics, "cannot format Rust interface output: {error}")
            }
            rust_emit::EmitError::Growth(grow) => writeln!(
                diagnostics,
                "Rust interface collection did not grow: {}",
                grow_message(*grow)
            ),
            rust_emit::EmitError::Malformed => {
                writeln!(diagnostics, "cannot emit Rust interface: unsupported model definition")
            }
        },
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
            ConstructionError::Growth(grow) => writeln!(
                diagnostics,
                "the operations collection did not grow: {}",
                grow_message(grow)
            ),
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
        LowerError::Growth(grow) => writeln!(
            diagnostics,
            "a collection of the C target did not grow: {}",
            grow_message(*grow)
        ),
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
        NameError::InvalidCrateName => {
            "crate name must start with an ASCII letter and contain only letters, digits, `-`, or `_`"
        }
        NameError::ReservedCrateName => {
            "crate name or its `-c`/`-link-root` sibling collides with a core dependency"
        }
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
