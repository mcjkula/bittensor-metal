//! Admitted variant readers for sequence elements with byte and unit payloads.

extern crate alloc;

use alloc::collections::BTreeMap;

use metadata::depth::Depth;
use metadata::registry::{Primitive, TypeDef, TypeId};

use crate::growth;
use crate::model::{Model, Type};
use crate::rust::source::Source;
use crate::rust::{self, RenderError, literal, naming};

mod text;

/// The tags grouped by the reader of their payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Item {
    /// The source type of the variant.
    id: TypeId,
    /// The primitive payload readers, in wire order, and their tags.
    arms: BTreeMap<Vec<Field>, Vec<u8>>,
    /// The upstream path of a reader that returns a public payload.
    module: Option<String>,
}

const _: () = assert!(size_of::<Item>() == 56, "the variant type and its admitted payloads");

/// Distinct payloads in the typed byte grammar: unit, bytes, and engine with bytes.
const PAYLOAD_FORMS: usize = 3;

/// What an admitted variant reader returns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Output {
    /// The unread suffix.
    Suffix,
    /// The decoded byte payload and its unread suffix.
    Payload,
}

/// The wire data read by one payload field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Field {
    /// Its elements have a compact count.
    Bytes,
    /// Its bytes have a fixed extent.
    Array(u32),
}

/// The bytes represented by one admitted payload field.
enum Payload {
    /// A validated unit field occupies no bytes.
    Unit,
    /// A field has a primitive reader.
    Read(Field),
}

impl Item {
    /// Returns the original type id of the item.
    pub(crate) const fn id(&self) -> TypeId {
        self.id
    }

    /// Reports whether any arm reads a fixed array.
    pub(crate) fn reads_array(&self) -> bool {
        self.arms.keys().any(|fields| fields.iter().any(|field| matches!(field, Field::Array(_))))
    }

    /// Names the module of the reader, using the type id for a private unnamed reader.
    pub(crate) fn module(&self) -> String {
        match &self.module {
            Some(module) => module.clone(),
            None => format!("type{}", self.id.get()),
        }
    }

    /// Names the module when the reader can return its payload.
    pub(crate) fn payload_module(&self) -> Option<&str> {
        self.module.as_deref()
    }

    /// Tests the exact field forms that a typed reader can return.
    fn payload_forms(arms: &BTreeMap<Vec<Field>, Vec<u8>>) -> bool {
        arms.len() == PAYLOAD_FORMS
            && arms.keys().all(|fields| {
                matches!(fields.as_slice(), [] | [Field::Bytes] | [Field::Array(4), Field::Bytes])
            })
    }
}

/// Selects a whole variant when all its payloads have admitted readers at `depth`.
pub(crate) fn lower(
    model: &Model<'_>,
    ty: &Type<'_>,
    depth: Depth,
) -> Result<Option<Item>, RenderError> {
    let TypeDef::Variant(variants) = ty.source.type_def else { return Ok(None) };
    if ty.recursive || variants.is_empty() {
        return Ok(None);
    }
    let mut arms: BTreeMap<Vec<Field>, Vec<u8>> = BTreeMap::new();
    for variant in variants.iter() {
        let Ok(variant) = variant else { return Err(RenderError::Malformed) };
        let mut fields = Vec::new();
        for field in variant.fields.iter() {
            let Ok(field) = field else { return Err(RenderError::Malformed) };
            let Some(read) = payload(model, field.ty, depth)? else { return Ok(None) };
            if let Payload::Read(read) = read {
                growth::push(&mut fields, read, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
            }
        }
        let tags = arms.entry(fields).or_insert(Vec::new());
        growth::push(tags, variant.index, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
    }
    let module = if !ty.path.is_empty() && Item::payload_forms(&arms) {
        Some(naming::module_name(&ty.path.join(&b'_'))?)
    } else {
        None
    };
    Ok(Some(Item { id: ty.source.type_id, arms, module }))
}

/// Resolves a payload field one level under the variant. A unit field consumes no bytes.
fn payload(model: &Model<'_>, ty: TypeId, parent: Depth) -> Result<Option<Payload>, RenderError> {
    let Ok(depth) = parent.descend() else { return Ok(None) };
    let definition = model.require(ty).map_err(RenderError::Model)?.source.type_def;
    let (child, read) = match definition {
        TypeDef::Tuple(items) if items.is_empty() => return Ok(Some(Payload::Unit)),
        TypeDef::Composite(fields) if fields.is_empty() => return Ok(Some(Payload::Unit)),
        TypeDef::Array { len: 0, ty: _ } => return Ok(Some(Payload::Unit)),
        TypeDef::Array { len, ty: element } => (element, Field::Array(len)),
        TypeDef::Sequence(element) => (element, Field::Bytes),
        TypeDef::Tuple(_)
        | TypeDef::Composite(_)
        | TypeDef::Variant(_)
        | TypeDef::Primitive(_)
        | TypeDef::Compact(_)
        | TypeDef::BitSequence(_) => return Ok(None),
    };
    let child = model.require(child).map_err(RenderError::Model)?;
    if child.source.type_def == TypeDef::Primitive(Primitive::U8) && depth.require(1).is_ok() {
        Ok(Some(Payload::Read(read)))
    } else {
        Ok(None)
    }
}

/// Writes the reader for the prefix of one element.
pub(crate) fn write(writer: &mut Source, item: &Item) -> Result<(), RenderError> {
    if item.arms.keys().any(|fields| fields.contains(&Field::Bytes)) {
        writer.text("use scale::sequence;\n\n")?;
    }
    writer.text(
        "use crate::fixed::{self, DecodeError};\nuse crate::sequence::output::SequenceError;\n\n",
    )?;
    let form = if item.payload_module().is_some() { Output::Payload } else { Output::Suffix };
    if form == Output::Payload {
        writer.text(text::PAYLOAD)?;
    }
    writer.text("/// Reads one admitted variant and returns the suffix after its payload.\n")?;
    let signature = if form == Output::Payload {
        "pub fn read(input: &[u8]) -> Result<(Variant<'_>, &[u8]), SequenceError>"
    } else {
        "pub(crate) fn read(input: &[u8]) -> Result<&[u8], SequenceError>"
    };
    writer.line(format_args!("{signature} {{\n    let (tag, rest) = fixed::scalar::<u8>(input).map_err(SequenceError::Item)?;\n    match tag {{\n"))?;
    for (fields, tags) in &item.arms {
        write_arm(writer, fields, &literal::tag_pattern(tags)?, form)?;
    }
    writer.text("        _ => Err(SequenceError::Item(DecodeError::InvalidTag)),\n    }\n}\n")
}

/// Writes one group of tags that are read from the same wire fields.
fn write_arm(
    writer: &mut Source,
    fields: &[Field],
    pattern: &str,
    form: Output,
) -> Result<(), RenderError> {
    let payload = form == Output::Payload;
    if fields.is_empty() {
        let result = if payload {
            "Ok((Variant { tag, payload: Payload::Empty }, rest))"
        } else {
            "Ok(rest)"
        };
        return writer.line(format_args!("        {pattern} => {result},\n"));
    }
    writer.line(format_args!("        {pattern} => {{\n"))?;
    for field in fields {
        match *field {
            Field::Bytes => {
                let binding = if payload { "bytes" } else { "_" };
                writer.line(format_args!("            let ({binding}, rest) = sequence::decode_bytes(rest).map_err(SequenceError::Bytes)?;\n"))?;
            }
            Field::Array(length) => {
                let binding = if payload { "engine_id" } else { "_" };
                writer.line(format_args!("            let ({binding}, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; {length}]).map_err(SequenceError::Item)?;\n"))?;
            }
        }
    }
    let result = if !payload {
        "Ok(rest)"
    } else if fields.len() == 1 {
        "Ok((Variant { tag, payload: Payload::Bytes(bytes) }, rest))"
    } else {
        "Ok((Variant { tag, payload: Payload::Engine { engine_id, bytes } }, rest))"
    };
    writer.line(format_args!("            {result}\n        }}\n"))
}
