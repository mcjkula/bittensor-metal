//! Storage map keys whose components have fixed SCALE encodings.

use core::ops::Range;

use metadata::decode::pallet::StorageHasher;
use metadata::storage;

use crate::header::Target;
use crate::model::Model;
use crate::model::operation::{OperationDefinition, Parameter};
use crate::rust::import::{Reference, Root};
use crate::rust::layout::{Layouts, Place};
use crate::rust::naming::{self, ItemPath};
use crate::rust::source::{Package, Source};
use crate::rust::{self, RenderError, export, member, structure};
use crate::{cast, growth};

/// The ranges of one component before and after it is hashed.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Part {
    /// The hash prescribed by the metadata.
    hasher: StorageHasher,
    /// The range in the concatenated SCALE encodings.
    encoded: Range<u32>,
    /// The range in the resulting key, after the pallet and entry prefix.
    hashed: Range<u32>,
}

const _: () = assert!(size_of::<Part>() == 20, "the hasher and two 32-bit ranges");

/// A storage map key of fixed encoded size.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapKey {
    /// The module of the entry.
    module: Vec<String>,
    /// The pallet and entry name.
    source: String,
    /// The pallet name.
    pallet: String,
    /// The C export that writes the key.
    function: String,
    /// The admitted layout of the supplied key components.
    layout: usize,
    /// The hashed pallet and entry names.
    prefix: [u8; storage::PREFIX_BYTES],
    /// The components in key order.
    parts: Vec<Part>,
    /// The total size of the resulting key.
    bytes: u32,
}

const _: () = assert!(
    size_of::<MapKey>() == 168,
    "a module, three names, a prefix, the components and two sizes",
);

impl MapKey {
    /// Returns the C export function name.
    pub(crate) fn function(&self) -> &str {
        &self.function
    }

    /// Returns the C layout of this key.
    pub(crate) const fn layout(&self) -> usize {
        self.layout
    }
}

/// Returns the map keys with a fixed, unchecked encoding of every component.
pub fn lower(
    model: &Model<'_>,
    target: &Target<'_>,
    layouts: &mut Layouts,
) -> Result<Vec<MapKey>, RenderError> {
    let mut maps = Vec::new();
    // reason: the header target names the operations of the model in order.
    for (operation, names) in model.operations.iter().zip(&target.operations) {
        let OperationDefinition::Storage { parameters, prefix, output: _, hashers } =
            &operation.definition
        else {
            continue;
        };
        if parameters.is_empty() {
            continue;
        }
        let Some(parts) = parts(model, parameters, hashers)? else { continue };
        let last = parts.last().ok_or(RenderError::Malformed)?;
        let bytes = last.hashed.end;
        let input = names.input.as_ref().ok_or(RenderError::Malformed)?;
        let module = rust::operation::module_path(rust::storage::STORAGE, operation)?;
        let source = rust::operation::source(operation);
        let place = Place {
            path: ItemPath { module: module.clone(), name: String::from("Key") },
            source: format!("the key of the storage entry `{source}`"),
            c_name: input.ty.clone(),
        };
        let members = member::parameters(model, parameters)?;
        let checkpoint = layouts.len();
        let layout = layouts.declare(place, &input.fields, Some(last.encoded.end), &members)?;
        if layouts.get(layout)?.checked {
            layouts.truncate(checkpoint);
            continue;
        }
        let key = MapKey {
            module,
            source,
            pallet: naming::text(operation.name.namespace),
            function: input.function.clone(),
            layout,
            prefix: *prefix,
            parts,
            bytes,
        };
        growth::push(&mut maps, key, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
    }
    Ok(maps)
}

/// Returns the consecutive bounds of the admitted fixed components.
fn parts(
    model: &Model<'_>,
    parameters: &[Parameter<'_>],
    hashers: &[StorageHasher],
) -> Result<Option<Vec<Part>>, RenderError> {
    if parameters.len() != hashers.len() {
        return Err(RenderError::Malformed);
    }
    let mut parts = Vec::new();
    let mut encoded_start: u32 = 0;
    let Ok(mut hashed_start) = u32::try_from(storage::PREFIX_BYTES) else {
        return Err(RenderError::SizeOverflow);
    };
    // reason: the admitted storage entry supplies one hasher per component.
    for (parameter, &hasher) in parameters.iter().zip(hashers) {
        let ty = model.type_by_id(parameter.ty).ok_or(RenderError::Malformed)?;
        let Some(size) = ty.fixed_size.filter(|&size| size != 0) else { return Ok(None) };
        let Ok(hashed_bytes) = storage::hashed_key_len(hasher, cast::widen_u32_to_usize(size))
        else {
            return Err(RenderError::SizeOverflow);
        };
        let Ok(hashed_size) = u32::try_from(hashed_bytes) else {
            return Err(RenderError::SizeOverflow);
        };
        let encoded_end = encoded_start.checked_add(size).ok_or(RenderError::SizeOverflow)?;
        let hashed_end = hashed_start.checked_add(hashed_size).ok_or(RenderError::SizeOverflow)?;
        let part =
            Part { hasher, encoded: encoded_start..encoded_end, hashed: hashed_start..hashed_end };
        growth::push(&mut parts, part, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
        encoded_start = encoded_end;
        hashed_start = hashed_end;
    }
    Ok(Some(parts))
}

/// Writes the native encoder of each fixed storage map key.
pub fn write_interface(
    package: &mut Package,
    layouts: &Layouts,
    keys: &[MapKey],
) -> Result<(), RenderError> {
    for key in keys {
        rust::storage::describe(package, &key.module, &key.pallet)?;
        let module = package.module(&key.module)?;
        module.doc = format!("The storage entry `{}`.", key.source);
        let _: bool = module.locals.insert(String::from("encode_into"));
        let writer = &mut module.items;
        writer.doc("", "///", "The bytes of the encoded storage key, including its prefix.")?;
        writer.line(format_args!("pub const KEY_BYTES: usize = {};\n\n", key.bytes))?;
        writer.doc("", "///", "The hashed pallet and entry names.")?;
        writer.line(format_args!("const PREFIX: [u8; {}] = [", key.prefix.len()))?;
        for byte in key.prefix {
            writer.line(format_args!("0x{byte:02X}, "))?;
        }
        writer.text("];\n\n")?;
        write_encoder(writer, key, layouts.get(key.layout)?.size)?;
    }
    Ok(())
}

/// Writes the key encoder, which composes the admitted layouts and storage operations.
fn write_encoder(writer: &mut Source, key: &MapKey, layout_bytes: u32) -> Result<(), RenderError> {
    writer.doc(
        "",
        "///",
        &format!("Writes the storage key of `{}` and returns its length.", key.source),
    )?;
    let borrow = if layout_bytes <= structure::BY_VALUE_BYTES { "" } else { "&" };
    writer.line(format_args!(
        "pub fn encode_into(key: {borrow}Key, output: &mut [u8]) -> Result<usize, "
    ))?;
    let error = Reference::new(Root::Scale, &["output", "EncodeError"]);
    writer.name(error.clone())?;
    writer.text("> {\n    let key_output = output.first_chunk_mut::<KEY_BYTES>().ok_or(")?;
    writer.name(error.clone())?;
    writer.text("::OutputTooSmall)?;\n    let mut encoded = [0; Key::ENCODED_BYTES];\n    let _: &mut [u8] = key.encode_parts_into(&mut encoded)?;\n    let prefix = key_output.first_chunk_mut::<{PREFIX.len()}>().ok_or(")?;
    writer.name(error.clone())?;
    writer.text("::OutputTooSmall)?;\n    *prefix = PREFIX;\n")?;
    for part in &key.parts {
        write_part(writer, part, &error)?;
    }
    writer.text("    Ok(KEY_BYTES)\n}\n")
}

/// Writes one core storage-key composition over the admitted ranges.
fn write_part(writer: &mut Source, part: &Part, error: &Reference) -> Result<(), RenderError> {
    writer.text("    let _: usize = ")?;
    writer.name(Reference::new(Root::Metadata, &["storage", "write_hashed_key"]))?;
    writer
        .line(format_args!("(encoded.get({}..{}).ok_or(", part.encoded.start, part.encoded.end))?;
    writer.name(error.clone())?;
    writer.text("::OutputTooSmall)?, ")?;
    writer.name(Reference::new(Root::Metadata, &["decode", "pallet", "StorageHasher"]))?;
    let hasher = hasher_name(part.hasher);
    writer.line(format_args!(
        "::{hasher}, key_output.get_mut({}..{}).ok_or(",
        part.hashed.start, part.hashed.end
    ))?;
    writer.name(error.clone())?;
    writer.text("::OutputTooSmall)?).ok_or(")?;
    writer.name(error.clone())?;
    writer.text("::OutputTooSmall)?;\n")
}

/// Returns the Rust variant spelling of a metadata storage hasher.
pub(crate) const fn hasher_name(hasher: StorageHasher) -> &'static str {
    match hasher {
        StorageHasher::Blake2_128 => "Blake2_128",
        StorageHasher::Blake2_256 => "Blake2_256",
        StorageHasher::Blake2_128Concat => "Blake2_128Concat",
        StorageHasher::Twox128 => "Twox128",
        StorageHasher::Twox256 => "Twox256",
        StorageHasher::Twox64Concat => "Twox64Concat",
        StorageHasher::Identity => "Identity",
    }
}

/// Writes the C exports of the fixed storage map keys.
pub fn write_exports(
    package: &mut Package,
    layouts: &Layouts,
    keys: &[MapKey],
) -> Result<(), RenderError> {
    for key in keys {
        rust::storage::describe(package, &key.module, &key.pallet)?;
        let module = package.module(&key.module)?;
        module.doc = format!("The C storage interface of `{}`.", key.source);
        let _: bool = module.locals.insert(key.function.clone());
        write_function(&mut module.items, key, layouts)?;
    }
    Ok(())
}

/// Writes the C key encoder of one storage entry.
fn write_function(writer: &mut Source, key: &MapKey, layouts: &Layouts) -> Result<(), RenderError> {
    writer.doc("", "///", &format!(
        "Writes the storage key of `{}` and reports its length.\n\n# Safety\n\nA non-null `key` has readable storage for one `Key`. When `output.len` is nonzero and its pointer is non-null, the bytes are writable. A non-null `output_written` is valid for one `usize`.",
        key.source,
    ))?;
    let mut key_type = Source::EMPTY;
    key_type.name(export::interface(structure::reference(layouts, key.layout)?))?;
    let mut length_type = Source::EMPTY;
    length_type.text("usize")?;
    let mut_slice = Reference::new(Root::CInterface, &["slice", "MutSlice"]);
    writer.line(format_args!(
        "#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {}(key: ",
        key.function
    ))?;
    export::write_pointer(writer, &key_type)?;
    writer.text(", output: ")?;
    writer.name(mut_slice.clone())?;
    writer.text(", output_written: ")?;
    export::write_pointer(writer, &length_type)?;
    writer.text(") -> ")?;
    writer.name(export::status())?;
    writer.text(" {\n")?;
    export::write_safety(writer, &[" the caller lends the key and the two destinations."])?;
    writer.text("    ")?;
    writer.name(Reference::new(Root::Local, &["status", "from_result"]))?;
    writer.text("(unsafe { encode_key(key, output, output_written) })\n}\n\n")?;
    writer.doc(
        "",
        "///",
        "Admits the key and outputs, then writes the encoded storage key.\n\n# Safety\n\nThe caller lends the key and both destinations.",
    )?;
    writer.text("unsafe fn encode_key(key: ")?;
    export::write_pointer(writer, &key_type)?;
    writer.text(", output: ")?;
    writer.name(mut_slice)?;
    writer.text(", output_written: ")?;
    export::write_pointer(writer, &length_type)?;
    writer.text(") -> Result<(), ")?;
    writer.name(export::status())?;
    writer.text("> {\n")?;
    export::write_safety(writer, &[" the caller lends the key and the two destinations."])?;
    writer.text("    unsafe { ")?;
    writer.name(Reference::new(Root::Local, &[rust::storage::STORAGE, "write_map_key"]))?;
    let by_value = layouts.get(key.layout)?.size <= structure::BY_VALUE_BYTES;
    writer.text("(key, ")?;
    if by_value {
        writer.text("|key, target| ")?;
    }
    let mut encode = key.module.clone();
    encode.push(String::from("encode_into"));
    writer.name(Reference { root: Root::Interface, path: encode })?;
    if by_value {
        writer.text("(*key, target)")?;
    }
    writer.text(", ")?;
    let mut key_bytes = key.module.clone();
    key_bytes.push(String::from("KEY_BYTES"));
    writer.name(Reference { root: Root::Interface, path: key_bytes })?;
    writer.text(", output, output_written) }\n}\n")
}
