//! Unified standalone package emission for generated Rust (`interface/`) and C (`<header>.h`,
//! `c/`, `link_root/`) runtime interfaces.

use core::fmt::{self, Write as _};

use bittensor_metadata::decode::FixedSizeError;
use bittensor_metadata::decode::open::Metadata;

use crate::admission::Admitted;
use crate::growth::{self, GrowError};
use crate::header::{self, LowerError, Target};
use crate::model::ModelError;
use crate::names::{NameError, RuntimeName, RustNameError};
use crate::{c_emit, rust_emit};

/// The most items, modules, pieces or files one collection of the Rust target holds.
pub const MAX_ITEMS: usize = 1 << 16;

/// How generated standalone `Cargo.toml` manifests reference the core Bittensor crates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DependencySource {
    /// Local path to the repository's `core` directory (e.g. `core/scale`, `core/c`, ...).
    Path(String),
    /// Git repository URL and optional pinned revision.
    Git {
        /// Repository URL.
        url: String,
        /// Optional commit SHA or tag.
        rev: Option<String>,
    },
}

/// Which generated artifacts [`emit`] produces.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmitTarget {
    /// Emit the C header, standalone `c/` and `link_root/` packages, and standalone `interface/`.
    All,
    /// Emit only the standalone Rust `interface/` package.
    RustOnly,
    /// Emit only the C header and standalone `c/` and `link_root/` packages.
    COnly,
}

/// Options controlling standalone package emission.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmitOptions<'options> {
    /// Artifacts to emit (`All`, `RustOnly`, or `COnly`).
    pub target: EmitTarget,
    /// Core crate dependency coordinates for generated standalone `Cargo.toml` manifests.
    pub dependencies: DependencySource,
    /// Optional C prefix stem override.
    pub prefix_override: Option<&'options [u8]>,
    /// Optional Rust base Cargo crate name override.
    pub crate_name_override: Option<&'options str>,
}

/// Reasons standalone artifact emission failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EmitAllError {
    /// C implementation package emission failed.
    CEmit(Box<c_emit::EmitError>),
    /// C header rendering failed.
    FormatHeader(fmt::Error),
    /// A file collection exceeded its growth bound.
    Growth(GrowError),
    /// C header lowering failed.
    Lower(Box<LowerError>),
    /// Runtime naming failed.
    Name(NameError),
    /// Rust interface package emission failed.
    RustEmit(Box<rust_emit::EmitError>),
}

/// Reasons the Rust target of a runtime is not rendered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RenderError {
    /// A collection of the target did not grow; the inner error says why.
    Growth(GrowError),
    /// An item cannot be told apart from another name of its file through its modules.
    ImportCollision,
    /// A derived module or field name is a Rust keyword or a module name NAME-9 bans.
    Keyword {
        /// The name.
        name: String,
    },
    /// The model and its C target disagree, or hold a definition this target has no form for.
    Malformed,
    /// A question about the model has no answer; the inner error says why.
    Model(ModelError),
    /// Two types take one module, or a type's module is also a scale-info module.
    ModuleCollision {
        /// The module, its segments joined with `::`.
        module: String,
    },
    /// A name is not derived; the inner error says why.
    Name(NameError),
    /// A value nests deeper than the metadata allows types to.
    NestingTooDeep,
    /// The depth facts of a registry type cannot be determined.
    Registry(FixedSizeError),
    /// The Rust names of two types collide; the inner error names them.
    RustName(RustNameError),
    /// The fields of a layout encode to another size than its type.
    SizeMismatch {
        /// What the layout lays out.
        source: String,
    },
    /// A size does not fit its integer.
    SizeOverflow,
    /// One or more C exports declared by the header were not lowered to Rust.
    UnloweredExports {
        /// Number of unlowered header exports.
        count: usize,
        /// The first unlowered C export symbol.
        first: String,
    },
    /// A reserved variant and another variant of the same enum take the same native name.
    VariantNameCollision {
        /// The scale-info path and name of the reserved variant.
        name: String,
    },
}

/// One file of a generated package.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct File {
    /// The path below the output directory, its segments separated by `/`.
    pub path: String,
    /// The text.
    pub text: String,
}

const _: () = assert!(size_of::<File>() == 48, "a path string and a text string");

/// The rendered standalone `interface/`, `c/`, and `link_root/` package files of one runtime.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Interface {
    /// Emitted package files.
    files: Vec<File>,
}

/// Emits the requested artifacts for `admitted` according to `options`, returning every generated
/// file (including the C header `<file_stem>.h` when emitting C artifacts).
pub fn emit(
    admitted: Admitted<'_, '_>,
    options: &EmitOptions<'_>,
) -> Result<Vec<File>, EmitAllError> {
    let model = admitted.model();
    let runtime_name = RuntimeName::derive_with_options(
        model.identity.runtime_name,
        options.prefix_override,
        options.crate_name_override,
    )
    .map_err(EmitAllError::Name)?;
    let mut files = growth::with_room(96, MAX_ITEMS).map_err(EmitAllError::Growth)?;
    if matches!(options.target, EmitTarget::All | EmitTarget::COnly) {
        let target =
            header::lower_with_options(model, options.prefix_override, options.crate_name_override)
                .map_err(|failure| EmitAllError::Lower(Box::new(failure)))?;
        let mut header_text = String::new();
        header::render::header(&mut header_text, &target).map_err(EmitAllError::FormatHeader)?;
        let header_file =
            File { path: format!("{}.h", target.runtime_name.file_stem), text: header_text };
        growth::push(&mut files, header_file, MAX_ITEMS).map_err(EmitAllError::Growth)?;
        let c_files = c_emit::emit(admitted, &target, &options.dependencies)
            .map_err(|failure| EmitAllError::CEmit(Box::new(failure)))?;
        for file in c_files {
            growth::push(&mut files, file, MAX_ITEMS).map_err(EmitAllError::Growth)?;
        }
    }
    if matches!(options.target, EmitTarget::All | EmitTarget::RustOnly) {
        let rust_files = rust_emit::emit(admitted, &runtime_name, &options.dependencies)
            .map_err(|failure| EmitAllError::RustEmit(Box::new(failure)))?;
        for file in rust_files {
            growth::push(&mut files, file, MAX_ITEMS).map_err(EmitAllError::Growth)?;
        }
    }
    Ok(files)
}

/// Emits the standalone `interface/`, `c/`, and `link_root/` packages of `model` and `target`.
pub fn lower<'metadata>(
    model: Admitted<'_, 'metadata>,
    target: &Target<'metadata>,
    _metadata: &Metadata<'metadata>,
) -> Result<Interface, RenderError> {
    let deps = DependencySource::Path(String::from("../../../../../core"));
    let mut files = rust_emit::emit(model, &target.runtime_name, &deps)
        .map_err(|error| map_rust_emit_error(&error))?;
    let c_files = c_emit::emit(model, target, &deps).map_err(map_c_emit_error)?;
    for file in c_files {
        growth::push(&mut files, file, MAX_ITEMS).map_err(RenderError::Growth)?;
    }
    Ok(Interface { files })
}

/// Returns the rendered package files of `interface`.
pub fn render(interface: &Interface, _target: &Target<'_>) -> Result<Vec<File>, RenderError> {
    let mut output =
        growth::with_room(interface.files.len(), MAX_ITEMS).map_err(RenderError::Growth)?;
    for file in &interface.files {
        growth::push(&mut output, file.clone(), MAX_ITEMS).map_err(RenderError::Growth)?;
    }
    Ok(output)
}

/// Maps a [`c_emit::EmitError`] to [`RenderError`].
fn map_c_emit_error(error: c_emit::EmitError) -> RenderError {
    match error {
        c_emit::EmitError::Format(_) | c_emit::EmitError::Malformed => RenderError::Malformed,
        c_emit::EmitError::Growth(grow) => RenderError::Growth(grow),
        c_emit::EmitError::UnloweredExports { count, first } => {
            RenderError::UnloweredExports { count, first }
        }
    }
}

/// Maps a [`rust_emit::EmitError`] to [`RenderError`].
const fn map_rust_emit_error(error: &rust_emit::EmitError) -> RenderError {
    match *error {
        rust_emit::EmitError::Format(_) | rust_emit::EmitError::Malformed => RenderError::Malformed,
        rust_emit::EmitError::Growth(grow) => RenderError::Growth(grow),
    }
}

/// Writes one TOML dependency entry for `crate_name` under `deps`, escaping all TOML basic string
/// characters (including Windows backslashes and quotes).
pub(crate) fn write_toml_dep(
    crate_name: &str,
    subdir: &str,
    deps: &DependencySource,
    output: &mut String,
) -> fmt::Result {
    write!(output, "{crate_name} = {{ ")?;
    match deps {
        DependencySource::Path(core_dir) => {
            let trimmed = core_dir.trim_end_matches(['/', '\\']);
            output.push_str("path = ");
            write_toml_string(&format!("{trimmed}/{subdir}"), output)?;
        }
        DependencySource::Git { url, rev } => {
            output.push_str("git = ");
            write_toml_string(url, output)?;
            if let Some(commit) = rev {
                output.push_str(", rev = ");
                write_toml_string(commit, output)?;
            }
        }
    }
    writeln!(output, " }}")
}

/// First printable ASCII scalar value; lower values require `\uXXXX` escaping in TOML strings.
const ASCII_SPACE: u32 = 0x20;

/// Writes `value` as a properly escaped TOML basic string literal (`"..."`).
pub(crate) fn write_toml_string(value: &str, output: &mut String) -> fmt::Result {
    output.push('"');
    for ch in value.chars() {
        match ch {
            '\\' => output.push_str("\\\\"),
            '"' => output.push_str("\\\""),
            '\u{08}' => output.push_str("\\b"),
            '\t' => output.push_str("\\t"),
            '\n' => output.push_str("\\n"),
            '\u{0C}' => output.push_str("\\f"),
            '\r' => output.push_str("\\r"),
            control if u32::from(control) < ASCII_SPACE || control == '\u{7F}' => {
                write!(output, "\\u{:04X}", u32::from(control))?;
            }
            other => output.push(other),
        }
    }
    output.push('"');
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toml_dependency_escaping_handles_windows_paths_quotes_and_git_revs() {
        let mut output = String::new();
        write_toml_dep(
            "bittensor-scale",
            "scale",
            &DependencySource::Path(String::from(r#"C:\work\metal\core\"#)),
            &mut output,
        )
        .unwrap();
        assert_eq!(output, "bittensor-scale = { path = \"C:\\\\work\\\\metal\\\\core/scale\" }\n");

        output.clear();
        write_toml_dep(
            "bittensor-c",
            "c",
            &DependencySource::Git {
                url: String::from("https://example.invalid/repo\"name.git"),
                rev: Some(String::from("v0.1.0\\tag")),
            },
            &mut output,
        )
        .unwrap();
        assert_eq!(
            output,
            "bittensor-c = { git = \"https://example.invalid/repo\\\"name.git\", rev = \"v0.1.0\\\\tag\" }\n"
        );
    }
}
