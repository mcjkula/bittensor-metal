//! Direct-from-[`crate::model::Model`] standalone `#![no_std]` `#![forbid(unsafe_code)]` Rust
//! interface emitter (`interface/`).
//!
//! Lowers directly from [`crate::admission::Admitted`], [`crate::names::RuntimeName`], and
//! [`crate::rust::DependencySource`] with zero dependency on the C header target, emitting native
//! Rust types (`Option`, `Result`, `&[u8]`, `&str`, `&[T]`, `Cursor<'a, T>`), 100% of calls,
//! unwrapped `TransactionExtensions`, zeroizing signers, and static-dispatch codecs with zero
//! `wire_registry`.

use core::fmt;

use crate::admission::Admitted;
use crate::growth::{self, GrowError};
use crate::names::RuntimeName;
use crate::rust::{DependencySource, File};

mod calls_emit;
mod codec_emit;
mod extrinsic_emit;
mod naming;
mod ops_emit;
mod plan;
mod schema;
mod static_files;
mod types_emit;

/// Maximum files emitted by one standalone Rust `interface/` package generation.
pub const MAX_FILES: usize = 512;

/// Strict and reserved Rust 2024 keywords that require `r#` escaping when used as identifiers.
const RAW_ESCAPABLE_KEYWORDS: [&str; 48] = [
    "abstract", "as", "async", "await", "become", "box", "break", "const", "continue", "do", "dyn",
    "else", "enum", "extern", "false", "final", "fn", "for", "gen", "if", "impl", "in", "let",
    "loop", "macro", "match", "mod", "move", "mut", "override", "priv", "pub", "ref", "return",
    "static", "struct", "trait", "true", "try", "type", "typeof", "unsafe", "unsized", "use",
    "virtual", "where", "while", "yield",
];

/// Rust keywords that cannot be `r#`-escaped and take a trailing `_` instead.
const UNESCAPABLE_KEYWORDS: [&str; 4] = ["crate", "self", "Self", "super"];

/// Reasons standalone Rust interface emission failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EmitError {
    /// A formatting write failed.
    Format(fmt::Error),
    /// A collection exceeded its growth limit.
    Growth(GrowError),
    /// The admitted model held an unexpected or unsupported definition.
    Malformed,
}

impl From<fmt::Error> for EmitError {
    fn from(error: fmt::Error) -> Self {
        Self::Format(error)
    }
}

/// Emits the standalone `interface/` Cargo package directly from `admitted`, `runtime_name`, and
/// `deps`.
pub fn emit(
    admitted: Admitted<'_, '_>,
    runtime_name: &RuntimeName,
    deps: &DependencySource,
) -> Result<Vec<File>, EmitError> {
    let model = admitted.model();
    let plan = plan::Plan::build(model)?;
    let mut files = growth::with_room(64, MAX_FILES).map_err(EmitError::Growth)?;
    push_file(
        &mut files,
        "interface/Cargo.toml",
        static_files::manifest(model, runtime_name, deps)?,
    )?;
    push_file(&mut files, "interface/src/lib.rs", static_files::lib_rs(model, runtime_name)?)?;
    push_file(&mut files, "interface/src/runtime.rs", static_files::runtime_rs(model)?)?;
    push_file(&mut files, "interface/src/error.rs", static_files::error_rs())?;
    push_file(&mut files, "interface/src/cursor.rs", static_files::cursor_rs())?;
    push_file(&mut files, "interface/src/types.rs", types_emit::render(model, &plan)?)?;
    calls_emit::emit(model, &plan, &mut files)?;
    extrinsic_emit::emit(model, &plan, &mut files)?;
    ops_emit::emit(model, &plan, &mut files)?;
    codec_emit::emit(model, &plan, &mut files)?;
    Ok(files)
}

/// Appends one generated file within [`MAX_FILES`].
pub(crate) fn push_file(files: &mut Vec<File>, path: &str, text: String) -> Result<(), EmitError> {
    growth::push(files, File { path: String::from(path), text }, MAX_FILES)
        .map_err(EmitError::Growth)
}

/// Escapes `name` for use as a Rust `snake_case` field, module, or function identifier.
pub(crate) fn rust_ident(name: &str) -> String {
    if UNESCAPABLE_KEYWORDS.contains(&name) {
        format!("{name}_")
    } else if RAW_ESCAPABLE_KEYWORDS.contains(&name) {
        format!("r#{name}")
    } else {
        String::from(name)
    }
}

/// Escapes `name` for use as a Rust `PascalCase` type or enum variant identifier.
pub(crate) fn rust_pascal_ident(name: &str) -> String {
    if name == "Self" { String::from("Self_") } else { String::from(name) }
}

/// Formats `bytes` as a Rust byte-slice literal `&[0x01, 0x02, ...]`.
pub(crate) fn byte_slice_literal(bytes: &[u8]) -> Result<String, EmitError> {
    let mut output = String::with_capacity(bytes.len().saturating_mul(6).saturating_add(4));
    output.push_str("&[");
    for (index, &byte) in bytes.iter().enumerate() {
        if index != 0 {
            output.push_str(", ");
        }
        fmt::Write::write_fmt(&mut output, format_args!("0x{byte:02X}"))?;
    }
    output.push(']');
    Ok(output)
}
