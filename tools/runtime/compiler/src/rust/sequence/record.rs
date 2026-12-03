//! Borrowed composites returned whole and through a sequence cursor.

extern crate alloc;

use alloc::collections::BTreeSet;

use metadata::depth::Depth;
use metadata::registry::{TypeDef, TypeId};

use crate::header::Target;
use crate::header::layout::{Struct, View};
use crate::model::operation::OperationKind;
use crate::rust::decode::variant::event::Lower;
use crate::rust::decode::variant::event::borrowed::Borrowed;
use crate::rust::decode::variant::event::record::Record;
use crate::rust::decode::variant::event::tagged::Tagged;
use crate::rust::dynamic::Dynamic;
use crate::rust::import::{Reference, Root};
use crate::rust::naming::{self, ItemPath};
use crate::rust::sequence::{self, Item, Sequence};
use crate::rust::source::{Package, Source, Visibility};
use crate::rust::{self, Interface, RenderError, decode, export, operation, runtime_input};
use crate::{cast, growth};

/// A result operation sharing the reader of an admitted sequence item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Output {
    module: Vec<String>,
    source: String,
    export: String,
    native: Reference,
    reader: Source,
    mirror: Reference,
}

const _: () = assert!(size_of::<Output>() == 160, "the operation names, reader and output types");

/// Admits all remaining record, owned, nested, and tagged cursors in dependency order.
fn append_cursors(
    target: &Target<'_>,
    lower: &Lower<'_, '_>,
    owned: &decode::owned::Records,
    sequences: &mut Vec<Sequence>,
    lowered: &mut BTreeSet<String>,
) -> Result<(), RenderError> {
    // Bound: each pass admits at least one previously unlowered view cursor, so at most
    // `lower.views.len()` passes can make progress.
    for _ in 0..=lower.views.len() {
        let mut progress = false;
        for carrier in lower.views {
            let Some(view) = carrier.view.as_ref() else { continue };
            if lowered.contains(&view.next_function)
                || sequences.iter().any(|sequence| sequence.c_name == carrier.name)
            {
                continue;
            }
            if let Some(sequence) =
                lower_cursor(target, &lower.with_sequences(sequences), owned, carrier, view)?
            {
                let _: bool = lowered.insert(sequence.function.clone());
                growth::push(sequences, sequence, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
                progress = true;
            }
        }
        if !progress {
            break;
        }
    }
    Ok(())
}

/// Lowers a counted cursor whose C item matches a borrowed native record or tagged record.
fn lower_cursor(
    target: &Target<'_>,
    lower: &Lower<'_, '_>,
    owned: &decode::owned::Records,
    carrier: &Struct,
    view: &View,
) -> Result<Option<Sequence>, RenderError> {
    let index = carrier.type_index.ok_or(RenderError::Malformed)?;
    let ty =
        lower.model.types.get(cast::widen_u32_to_usize(index)).ok_or(RenderError::Malformed)?;
    let (id, length) = match ty.source.type_def {
        TypeDef::Sequence(id) => (id, None),
        TypeDef::Array { len, ty: id } => (id, Some(len)),
        TypeDef::BitSequence(_)
        | TypeDef::Compact(_)
        | TypeDef::Composite(_)
        | TypeDef::Primitive(_)
        | TypeDef::Tuple(_)
        | TypeDef::Variant(_) => return Ok(None),
    };
    if ty.recursive || lower.sequences.iter().any(|sequence| sequence.c_name == carrier.name) {
        return Ok(None);
    }
    let Some(item) = view.item_value_type.as_deref() else { return Ok(None) };
    let index_of_item = lower.model.type_index(id).ok_or(RenderError::Malformed)?;
    let owned = lower
        .names
        .get(cast::widen_u32_to_usize(index_of_item))
        .and_then(|path| owned.item(item, path));
    let position = item_position(lower, item, id)?;
    let item = if let Some(owned) = owned {
        Item::Owned(Box::new(owned))
    } else if let Some(record) = Record::lower_at(lower, item, id, Depth::ROOT, position.as_ref())?
    {
        Item::Record(Box::new(record))
    } else if let Some(cursor) =
        Borrowed::lower(lower.model, lower.views, lower.sequences, item, id)?
    {
        Item::Nested(Box::new(cursor))
    } else {
        let Some(tagged) = Tagged::lower(lower, item, id, Depth::ROOT)? else { return Ok(None) };
        if !tagged.is_borrowed() {
            return Ok(None);
        }
        Item::Tagged(Box::new(tagged))
    };
    sequence::sequence(target, carrier, view, index, length, item).map(Some)
}

/// Gives an ambiguous-path sequence item a deterministic positional module path.
fn item_position(
    lower: &Lower<'_, '_>,
    item: &str,
    id: TypeId,
) -> Result<Option<ItemPath>, RenderError> {
    let index = lower.model.type_index(id).ok_or(RenderError::Malformed)?;
    if lower.names.get(cast::widen_u32_to_usize(index)).is_some() {
        return Ok(None);
    }
    let ty = lower.model.require(id).map_err(RenderError::Model)?;
    if ty.path.is_empty() {
        return Ok(None);
    }
    let stem = item.strip_prefix(lower.type_prefix).ok_or(RenderError::Malformed)?;
    let stem = stem.trim_end_matches("View").trim_end_matches("Value");
    let leaf = ty.path.last().ok_or(RenderError::Malformed)?;
    let name = naming::spell(leaf, crate::names::Case::Pascal)?;
    Ok(Some(ItemPath {
        module: vec![
            String::from(naming::REGISTRY),
            String::from("items"),
            naming::module_name(stem.as_bytes())?,
        ],
        name,
    }))
}

/// Finds the composites that have both a direct result and an admitted sequence item.
fn lower_outputs(
    target: &Target<'_>,
    lower: &Lower<'_, '_>,
    dynamic: &Dynamic,
    lowered: &BTreeSet<String>,
) -> Result<Vec<(Sequence, Output)>, RenderError> {
    let mut records = Vec::new();
    // reason: the target names the operations of this same model in order.
    for (operation, named) in lower.model.operations.iter().zip(&target.operations) {
        if operation.kind() != OperationKind::RuntimeApi {
            continue;
        }
        let id = operation.output().ok_or(RenderError::Malformed)?;
        let output = named.output.as_ref().ok_or(RenderError::Malformed)?;
        if lowered.contains(&output.function) {
            continue;
        }
        let Some((carrier, view, index)) = cursor(lower, &output.ty, id)? else { continue };
        let Some(item) = lower_item(lower, &output.ty, id)? else { continue };
        let mut reader = Source::EMPTY;
        let (native, mirror) = match &item {
            Item::Record(record) => {
                let native = record.native(Root::Local);
                reader.name(native.clone())?;
                reader.text("::read")?;
                (native, record.mirror())
            }
            Item::Tagged(tagged) => {
                reader.name(tagged.reader())?;
                (tagged.reference(Root::Local), tagged.mirror())
            }
            Item::Fixed(_)
            | Item::Compact(_)
            | Item::Borrowed(_)
            | Item::Variant(_)
            | Item::Nested(_)
            | Item::Owned(_)
            | Item::Uninhabited(_) => return Err(RenderError::Malformed),
        };
        let input_owner = dynamic.composites.iter().any(|composite| {
            native.path.split_last().is_some_and(|(name, module)| {
                composite.path.name == *name && composite.path.module == module
            })
        });
        if input_owner {
            continue;
        }
        let result = Output {
            module: runtime_input::module_path(operation)?,
            source: operation::source(operation),
            export: output.function.clone(),
            native,
            reader,
            mirror,
        };
        let sequence = sequence::sequence(target, carrier, view, index, None, item)?;
        growth::push(&mut records, (sequence, result), rust::MAX_ITEMS)
            .map_err(RenderError::Growth)?;
    }
    Ok(records)
}

/// Admits a direct record or tagged record that borrows the input.
fn lower_item(lower: &Lower<'_, '_>, name: &str, id: TypeId) -> Result<Option<Item>, RenderError> {
    if let Some(record) = Record::lower(lower, name, id, Depth::ROOT)? {
        return if record.is_borrowed() {
            Ok(Some(Item::Record(Box::new(record))))
        } else {
            Ok(None)
        };
    }
    let tagged = Tagged::lower(lower, name, id, Depth::ROOT)?;
    Ok(tagged.filter(Tagged::is_borrowed).map(|tagged| Item::Tagged(Box::new(tagged))))
}

/// Adds the borrowed record cursors and returns their direct result operations.
pub(crate) fn append(
    target: &Target<'_>,
    lower: &Lower<'_, '_>,
    dynamic: &Dynamic,
    owned: &decode::owned::Records,
    sequences: &mut Vec<Sequence>,
    lowered: &mut BTreeSet<String>,
) -> Result<Vec<Output>, RenderError> {
    append_cursors(target, lower, owned, sequences, lowered)?;
    let matched = lower_outputs(target, &lower.with_sequences(sequences), dynamic, lowered)?;
    let mut outputs = Vec::new();
    for (sequence, output) in matched {
        if !sequences.iter().any(|previous| previous.c_name == sequence.c_name) {
            let _: bool = lowered.insert(sequence.function.clone());
            growth::push(sequences, sequence, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
        }
        let _: bool = lowered.insert(output.export.clone());
        growth::push(&mut outputs, output, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
    }
    Ok(outputs)
}

/// Locates an unanswered counted cursor whose direct item has the result's C type and metadata id.
fn cursor<'view>(
    lower: &Lower<'view, '_>,
    name: &str,
    id: TypeId,
) -> Result<Option<(&'view Struct, &'view View, u32)>, RenderError> {
    for carrier in lower.views {
        let Some(view) = &carrier.view else { continue };
        if view.item_value_type.as_deref() != Some(name)
            || lower.sequences.iter().any(|sequence| sequence.function == view.next_function)
        {
            continue;
        }
        let index = carrier.type_index.ok_or(RenderError::Malformed)?;
        let ty =
            lower.model.types.get(cast::widen_u32_to_usize(index)).ok_or(RenderError::Malformed)?;
        if !ty.recursive && ty.source.type_def == TypeDef::Sequence(id) {
            return Ok(Some((carrier, view, index)));
        }
    }
    Ok(None)
}

/// Writes the complete native result using the same reader as the cursor.
pub(crate) fn write_interface(
    package: &mut Package,
    interface: &Interface,
) -> Result<(), RenderError> {
    for sequence in &interface.sequences {
        if let Item::Record(record) = &sequence.item {
            record.write_interface(package, &interface.layouts, Visibility::Public)?;
        }
        if let Item::Tagged(tagged) = &sequence.item {
            tagged.write_interface(package, &interface.layouts, Visibility::Public)?;
        }
    }
    for output in &interface.sequence_records {
        let module = package.module(&output.module)?;
        if module.doc.is_empty() {
            module.doc = format!("The runtime result of `{}`.", output.source);
        }
        let _: bool = module.locals.insert(String::from("decode"));
        let writer = &mut module.items;
        writer.doc("", "///", &format!("Decodes `{}`.", output.source))?;
        writer.text("pub fn decode(input: &[u8]) -> Result<")?;
        writer.name(output.native.clone())?;
        writer.text("<'_>, ")?;
        writer.name(decode::error(Root::Local))?;
        writer.text("> {\n    ")?;
        writer.name(Reference::new(Root::Local, &["fixed", "complete"]))?;
        writer.text("(input, ")?;
        writer.append(&output.reader)?;
        writer.text(")\n}\n")?;
    }
    Ok(())
}

/// Writes the C result publication behind the existing ordered admission.
pub(crate) fn write_exports(package: &mut Package, outputs: &[Output]) -> Result<(), RenderError> {
    for output in outputs {
        let module = package.module(&output.module)?;
        if module.doc.is_empty() {
            module.doc = format!("The C result of `{}`.", output.source);
        }
        let writer = &mut module.items;
        writer.doc("", "///", &format!("Decodes `{}`.\n\n# Safety\nThe input stays readable and unwritten through all uses of the output. A non-null destination is writable.", output.source))?;
        let mut mirror = Source::EMPTY;
        mirror.name(output.mirror.clone())?;
        writer.line(format_args!(
            "#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {}(encoded: ",
            output.export
        ))?;
        writer.name(Reference::new(Root::CInterface, &["slice", "Slice"]))?;
        writer.text(", output_value: ")?;
        export::write_pointer(writer, &mirror)?;
        writer.text(") -> ")?;
        writer.name(export::status())?;
        writer.text(" {\n")?;
        export::write_safety(writer, &[" the caller lends the input and the destination."])?;
        writer.text("    ")?;
        writer.name(Reference::new(Root::Local, &["status", "from_result"]))?;
        writer.text("(unsafe { decode_output(encoded, output_value) })\n}\n\n")?;
        writer.doc("", "///", "Admits the destination and decodes the record.\n\n# Safety\n\nThe caller lends the input and destination.")?;
        writer.text("unsafe fn decode_output(encoded: ")?;
        writer.name(Reference::new(Root::CInterface, &["slice", "Slice"]))?;
        writer.text(", output_value: ")?;
        export::write_pointer(writer, &mirror)?;
        writer.text(") -> Result<(), ")?;
        writer.name(export::status())?;
        writer.text("> {\n")?;
        export::write_safety(writer, &[" the caller lends the input and the destination."])?;
        writer.text("    unsafe { ")?;
        writer.name(Reference::new(Root::Local, &[decode::export::DECODE, "read_layout"]))?;
        writer.text("(encoded, output_value, |input| ")?;
        let mut operation = output.module.clone();
        operation.push(String::from("decode"));
        writer.name(Reference { root: Root::Interface, path: operation })?;
        writer.text("(input).map(")?;
        writer.append(&mirror)?;
        writer.text("::from)) }\n}\n")?;
    }
    Ok(())
}
