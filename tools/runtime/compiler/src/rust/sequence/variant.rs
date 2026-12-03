//! The tagged byte payloads whose complete frozen C output can be published.

use metadata::registry::{Primitive, TypeDef, TypeId};

use crate::header::Target;
use crate::header::layout::{Field, FieldType, Scalar, View};
use crate::model::Model;
use crate::rust::import::{Reference, Root};
use crate::rust::source::Source;
use crate::rust::{RenderError, sequence};

mod text;

/// The C representation of a decoded variant with an optional byte payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Variant {
    /// The reader module named for the upstream type.
    module: String,
    /// The tag of the byte cursor that the C payload carries.
    byte_tag: u32,
}

impl Variant {
    /// Names an item of this variant's reader.
    pub fn reference(&self, root: Root, name: &str) -> Reference {
        Reference::new(root, &[sequence::SEQUENCE, "output", "item", &self.module, name])
    }
}

/// Checks the frozen tag and union against the reader's unit, byte and engine forms.
pub(crate) fn lower(
    model: &Model<'_>,
    target: &Target<'_>,
    cursor: &View,
    id: TypeId,
    module: &str,
) -> Result<Option<Variant>, RenderError> {
    let name = cursor.item_value_type.as_deref().ok_or(RenderError::Malformed)?;
    let candidate = target.view_types.iter().find(|view| view.name == name);
    let candidate = candidate.ok_or(RenderError::Malformed)?;
    if candidate.type_id != Some(id) {
        return Ok(None);
    }
    let [kind, value] = candidate.fields.as_slice() else { return Ok(None) };
    let FieldType::UnionFields(arms) = &value.ty else { return Ok(None) };
    if kind.ty != FieldType::Scalar(Scalar::U8)
        || kind.array_len.is_some()
        || value.array_len.is_some()
    {
        return Ok(None);
    }
    let mut bytes = None;
    for arm in arms {
        let FieldType::Fields(fields) = &arm.ty else { return Ok(None) };
        let Some(field) = byte_field(fields) else { return Ok(None) };
        let FieldType::Named(field) = &field.ty else { return Ok(None) };
        if bytes.is_some_and(|previous| previous != field.as_str()) {
            return Ok(None);
        }
        bytes = Some(field.as_str());
    }
    let Some(bytes) = bytes else { return Ok(None) };
    let declaration = target.view_types.iter().find(|view| view.name == bytes);
    let declaration = declaration.ok_or(RenderError::Malformed)?;
    let child = declaration.type_id.ok_or(RenderError::Malformed)?;
    let child = model.require(child).map_err(RenderError::Model)?;
    let TypeDef::Sequence(element) = child.source.type_def else { return Ok(None) };
    let element = model.require(element).map_err(RenderError::Model)?;
    if declaration.view.is_none() || element.source.type_def != TypeDef::Primitive(Primitive::U8) {
        return Ok(None);
    }
    let index = declaration.type_index.ok_or(RenderError::Malformed)?;
    Ok(Some(Variant { module: String::from(module), byte_tag: sequence::tag(index)? }))
}

/// Selects the cursor field from one direct payload or an engine id and its payload.
fn byte_field(fields: &[Field]) -> Option<&Field> {
    match fields {
        [bytes] if bytes.array_len.is_none() => Some(bytes),
        [engine, bytes]
            if engine.array_len == Some(4)
                && engine.ty == FieldType::Scalar(Scalar::U8)
                && bytes.array_len.is_none() =>
        {
            Some(bytes)
        }
        _ => None,
    }
}

/// Writes the lossless C publication of the reader's item.
pub(crate) fn write(writer: &mut Source, variant: &Variant) -> Result<(), RenderError> {
    writer
        .text("/// The payload from the native variant reader.\ntype DecodedPayload<'input> = ")?;
    writer.name(variant.reference(Root::Interface, "Payload"))?;
    writer.text("<'input>;\n\n/// The tag of the payload's byte cursor.\n")?;
    writer.line(format_args!("const BYTE_TAG: usize = {};\n\n", variant.byte_tag))?;
    writer.text(text::VIEW)?;
    writer.text("/// Reads one variant and puts its fields into the complete C layout.\nfn read_item(input: &[u8]) -> Result<(Variant, &[u8]), ")?;
    writer
        .name(Reference::new(Root::Interface, &[sequence::SEQUENCE, "output", "SequenceError"]))?;
    writer.text("> {\n    let (value, rest) = ")?;
    writer.name(variant.reference(Root::Interface, "read"))?;
    writer.text("(input)?;\n")?;
    writer.text(text::CONVERT)
}
