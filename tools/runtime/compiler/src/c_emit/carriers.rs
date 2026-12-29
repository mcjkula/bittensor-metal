//! Emits `c/src/types.rs`: all `#[repr(C)]` C carrier structs, nested anonymous structs/unions,
//! unit-enum aliases, integer constants, and compile-time ABI assertions.

use core::fmt::Write as _;

use crate::c_emit::{self, EmitError};
use crate::header::Target;
use crate::header::layout::{Field, FieldType, PointerTarget, Struct};

/// Generated `c/src/types.rs` source.
pub(crate) struct RenderedCarriers {
    /// Complete contents of `c/src/types.rs`.
    pub source: String,
}

/// Renders `c/src/types.rs` from `target`.
pub(crate) fn render(target: &Target<'_>) -> Result<RenderedCarriers, EmitError> {
    let mut output = String::new();
    let mut nested = String::new();
    let mut nested_counter: usize = 0;
    writeln!(output, "//! Generated `#[repr(C)]` carriers mirroring the C header.\n")?;
    for integer in &target.integers {
        writeln!(output, "pub const {}: usize = {};", integer.name, integer.value)?;
    }
    if !target.integers.is_empty() {
        output.push('\n');
    }
    for alias in &target.aliases {
        writeln!(output, "pub type {} = {};", alias.name, c_emit::rust_type_for_c(&alias.target))?;
    }
    if !target.aliases.is_empty() {
        output.push('\n');
    }
    for decl in &target.dynamic_types {
        render_struct(decl, &mut nested, &mut nested_counter, &mut output)?;
    }
    if !nested.is_empty() {
        writeln!(output, "pub mod nested {{")?;
        output.push_str(&nested);
        writeln!(output, "}}\n")?;
    }
    write_layout_assertions(target, &mut output)?;
    Ok(RenderedCarriers { source: output })
}

/// Emits one top-level C struct (or cursor type alias) into `output`, appending any anonymous
/// nested structs/unions to `nested`.
fn render_struct(
    decl: &Struct,
    nested: &mut String,
    counter: &mut usize,
    output: &mut String,
) -> Result<(), EmitError> {
    if let [only] = decl.fields.as_slice()
        && let FieldType::AlignedStorage(bytes) = only.ty
    {
        let alias_target = match bytes {
            40 => "crate::support::SeqCursor",
            48 => "crate::support::ExtrinsicCursor",
            _ => return Err(EmitError::Malformed),
        };
        writeln!(output, "pub type {} = {alias_target};\n", decl.name)?;
        return Ok(());
    }
    writeln!(output, "#[derive(Clone, Copy)]")?;
    writeln!(output, "#[repr(C)]")?;
    if decl.fields.is_empty() {
        writeln!(output, "pub struct {} {{", decl.name)?;
        writeln!(output, "    pub _empty: [u8; 0],")?;
        writeln!(output, "}}\n")?;
        return Ok(());
    }
    writeln!(output, "pub struct {} {{", decl.name)?;
    for field in &decl.fields {
        let ty = render_field_type(field, nested, counter)?;
        let ident = c_emit::rust_field_ident(&field.name);
        writeln!(output, "    pub {ident}: {ty},")?;
    }
    writeln!(output, "}}\n")?;
    Ok(())
}

/// Renders the Rust type expression of one [`Field`], emitting anonymous nested structs/unions
/// into `nested`.
fn render_field_type(
    field: &Field,
    nested: &mut String,
    counter: &mut usize,
) -> Result<String, EmitError> {
    let base = match &field.ty {
        FieldType::Scalar(scalar) => String::from(scalar.rust_name()),
        FieldType::Size => String::from("usize"),
        FieldType::Slice => String::from("bittensor_c::slice::Slice"),
        FieldType::Named(name) => c_emit::rust_type_for_c(name),
        FieldType::Pointer { target, many: _ } => {
            let pointee = match target {
                PointerTarget::Scalar(scalar) => String::from(scalar.rust_name()),
                PointerTarget::Named(name) => c_emit::rust_type_for_c(name),
                PointerTarget::Void => String::from("core::ffi::c_void"),
            };
            format!("*const {pointee}")
        }
        FieldType::Fields(members) => emit_nested(members, NestedKind::Struct, nested, counter)?,
        FieldType::UnionFields(members) => {
            emit_nested(members, NestedKind::Union, nested, counter)?
        }
        FieldType::AlignedStorage(bytes) => format!("[u8; {bytes}]"),
    };
    match field.array_len {
        Some(len) => Ok(format!("[{base}; {len}]")),
        None => Ok(base),
    }
}

/// Distinguishes anonymous nested structs from unions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NestedKind {
    /// `#[repr(C)] pub struct`.
    Struct,
    /// `#[repr(C)] pub union`.
    Union,
}

/// Emits one anonymous nested struct or union inside `pub mod nested` and returns its path.
fn emit_nested(
    members: &[Field],
    kind: NestedKind,
    nested: &mut String,
    counter: &mut usize,
) -> Result<String, EmitError> {
    let id = *counter;
    *counter = counter.checked_add(1).ok_or(EmitError::Malformed)?;
    let (prefix, keyword) = match kind {
        NestedKind::Struct => ("S", "struct"),
        NestedKind::Union => ("U", "union"),
    };
    let name = format!("{prefix}{id}");
    let mut fields_text = String::new();
    for member in members {
        let ty = render_field_type(member, nested, counter)?;
        let ident = c_emit::rust_field_ident(&member.name);
        writeln!(fields_text, "        pub {ident}: {ty},")?;
    }
    writeln!(nested, "    #[derive(Clone, Copy)]")?;
    writeln!(nested, "    #[repr(C)]")?;
    writeln!(nested, "    pub {keyword} {name} {{")?;
    nested.push_str(&fields_text);
    writeln!(nested, "    }}\n")?;
    Ok(format!("crate::types::nested::{name}"))
}

/// Emits compile-time ABI assertions verifying base carriers, aliases, cursors, and slices.
fn write_layout_assertions(target: &Target<'_>, output: &mut String) -> Result<(), EmitError> {
    writeln!(output, "const _: () = assert!(")?;
    writeln!(output, "    size_of::<bittensor_c::crypto::account_ids::AccountId32>() == 32")?;
    writeln!(output, "        && size_of::<bittensor_c::evm::H160>() == 20")?;
    writeln!(output, "        && size_of::<bittensor_c::crypto::ecdsa::H256>() == 32")?;
    writeln!(output, "        && size_of::<bittensor_c::scale::U256>() == 32")?;
    writeln!(output, "        && size_of::<bittensor_c::subtensor::weights::NetUid>() == 2")?;
    writeln!(
        output,
        "        && size_of::<bittensor_c::runtime::mortality::RuntimeOptionalEra>() == 24"
    )?;
    writeln!(output, "        && size_of::<crate::support::SeqCursor>() == 40")?;
    writeln!(output, "        && align_of::<crate::support::SeqCursor>() == 8")?;
    writeln!(output, "        && size_of::<crate::support::ExtrinsicCursor>() == 48")?;
    writeln!(output, "        && align_of::<crate::support::ExtrinsicCursor>() == 8")?;
    for alias in &target.aliases {
        writeln!(
            output,
            "        && size_of::<{}>() == 1 && align_of::<{}>() == 1",
            alias.name, alias.name
        )?;
    }
    writeln!(output, ");")?;
    Ok(())
}
