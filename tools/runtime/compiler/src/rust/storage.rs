//! Storage keys whose bytes are completely determined by the metadata.

use crate::growth;
use crate::header::Target;
use crate::model::operation::OperationDefinition;
use crate::model::{self, Model};
use crate::rust::import::{Reference, Root};
use crate::rust::layout::Layouts;
use crate::rust::source::{Package, Source};
use crate::rust::storage::map::MapKey;
use crate::rust::{self, RenderError, export, naming};

pub mod map;
mod text;

/// The module of the storage entries.
pub(crate) const STORAGE: &str = "storage";

/// One storage entry with no key parameters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Key {
    /// The module of the entry.
    module: Vec<String>,
    /// The pallet and entry name.
    source: String,
    /// The pallet name.
    pallet: String,
    /// The C export that writes the key.
    function: String,
    /// The key, derived during admission of the storage declarations.
    bytes: [u8; model::STORAGE_PREFIX_BYTES],
}

impl Key {
    /// Returns the C export function name.
    pub(crate) fn function(&self) -> &str {
        &self.function
    }
}

/// Returns the storage keys that have no input parameters.
pub fn lower(model: &Model<'_>, target: &Target<'_>) -> Result<Vec<Key>, RenderError> {
    let mut keys = Vec::new();
    // reason: the header target names the operations of the model in order.
    for (operation, names) in model.operations.iter().zip(&target.operations) {
        let OperationDefinition::Storage { parameters, prefix, output: _, hashers: _ } =
            &operation.definition
        else {
            continue;
        };
        if !parameters.is_empty() {
            continue;
        }
        let input = names.input.as_ref().ok_or(RenderError::Malformed)?;
        let key = Key {
            module: rust::operation::module_path(STORAGE, operation)?,
            source: rust::operation::source(operation),
            pallet: naming::text(operation.name.namespace),
            function: input.function.clone(),
            bytes: *prefix,
        };
        growth::push(&mut keys, key, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
    }
    Ok(keys)
}

/// Writes the keys and their native encoders.
pub fn write_interface(package: &mut Package, keys: &[Key]) -> Result<(), RenderError> {
    write_parents(package, keys)?;
    for key in keys {
        let module = package.module(&key.module)?;
        module.doc = format!("The storage entry `{}`.", key.source);
        let writer = &mut module.items;
        writer.doc("", "///", &format!("The key of the storage entry `{}`.", key.source))?;
        writer.line(format_args!("pub const KEY: [u8; {}] = [", model::STORAGE_PREFIX_BYTES))?;
        for byte in key.bytes {
            writer.line(format_args!("0x{byte:02X}, "))?;
        }
        writer.text("];\n\n")?;
        writer.doc(
            "",
            "///",
            &format!("Writes the storage key of `{}` and returns its length.", key.source),
        )?;
        writer.text("pub fn encode_into(output: &mut [u8]) -> Result<usize, ")?;
        writer.name(Reference::new(Root::Scale, &["output", "EncodeError"]))?;
        writer.text("> {\n    let slot = output.first_chunk_mut::<{KEY.len()}>().ok_or(EncodeError::OutputTooSmall)?;\n    *slot = KEY;\n    Ok(KEY.len())\n}\n")?;
    }
    Ok(())
}

/// Writes the C exports and their common admission.
pub fn write_exports(
    package: &mut Package,
    layouts: &Layouts,
    keys: &[Key],
    maps: &[MapKey],
) -> Result<(), RenderError> {
    write_parents(package, keys)?;
    if keys.is_empty() && maps.is_empty() {
        return Ok(());
    }
    let parent = package.module(&[String::from(STORAGE)])?;
    parent.items.text(&text::SHARED.replace("SOUNDNESS:", export::SAFETY_TAG))?;
    if !keys.is_empty() {
        parent.items.text(&text::PLAIN.replace("SOUNDNESS:", export::SAFETY_TAG))?;
    }
    if !maps.is_empty() {
        parent.items.text(&text::MAP.replace("SOUNDNESS:", export::SAFETY_TAG))?;
    }
    for key in keys {
        let module = package.module(&key.module)?;
        module.doc = format!("The C storage interface of `{}`.", key.source);
        let _: bool = module.locals.insert(key.function.clone());
        write_function(&mut module.items, key)?;
    }
    map::write_exports(package, layouts, maps)
}

/// Writes the family and pallet module documentation.
fn write_parents(package: &mut Package, keys: &[Key]) -> Result<(), RenderError> {
    for key in keys {
        describe(package, &key.module, &key.pallet)?;
    }
    Ok(())
}

/// Documents the family and pallet of a storage entry.
pub(crate) fn describe(
    package: &mut Package,
    module: &[String],
    pallet: &str,
) -> Result<(), RenderError> {
    package.module(&[String::from(STORAGE)])?.doc = String::from("Storage entries by pallet.");
    let parent = module.get(..2).ok_or(RenderError::Malformed)?;
    package.module(parent)?.doc = format!("The storage entries of `{pallet}`.");
    Ok(())
}

/// Writes the storage key export of `key`.
fn write_function(writer: &mut Source, key: &Key) -> Result<(), RenderError> {
    let function = &key.function;
    writer.doc("", "///", &format!("Writes the storage key of `{}` and reports its length.\n\n# Safety\n\nWhen `output.len` is nonzero and its pointer is non-null, the referenced bytes are writable. A non-null `output_written` is valid for a write of one `usize`.", key.source))?;
    writer.line(format_args!(
        "#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {function}(output: "
    ))?;
    writer.name(Reference::new(Root::CInterface, &["slice", "MutSlice"]))?;
    writer.text(", output_written: ")?;
    let mut length = Source::EMPTY;
    length.text("usize")?;
    export::write_pointer(writer, &length)?;
    writer.text(") -> ")?;
    writer.name(export::status())?;
    writer.text(" {\n")?;
    export::write_safety(writer, &[" the caller guarantees both destinations for this call."])?;
    writer.text("    ")?;
    writer.name(Reference::new(Root::Local, &["status", "from_result"]))?;
    writer.text("(unsafe { ")?;
    writer.name(Reference::new(Root::Local, &[STORAGE, "write_key"]))?;
    writer.text("(")?;
    let mut encode = key.module.clone();
    encode.push(String::from("encode_into"));
    writer.name(Reference { root: Root::Interface, path: encode })?;
    writer.text(", ")?;
    let mut key_bytes = key.module.clone();
    key_bytes.push(String::from("KEY"));
    writer.name(Reference { root: Root::Interface, path: key_bytes })?;
    writer.text(".len(), output, output_written) })\n}\n")
}
