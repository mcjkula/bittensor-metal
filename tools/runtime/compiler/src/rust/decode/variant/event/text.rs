//! The borrowed SCALE string in a transparent C slice declaration.

use metadata::registry::{Primitive, TypeDef, TypeId};

use crate::header::layout::FieldType;
use crate::rust::decode::variant::event::payload::Lower;
use crate::rust::import::{Reference, Root};
use crate::rust::source::Package;
use crate::rust::{RenderError, naming};

/// Reports whether the C declaration contains the slice of a decoded SCALE string.
pub(crate) fn lower(lower: &Lower<'_, '_>, c_name: &str, id: TypeId) -> Result<bool, RenderError> {
    let Some(carrier) = lower.views.iter().find(|view| view.name == c_name) else {
        return Ok(false);
    };
    let [field] = carrier.fields.as_slice() else { return Ok(false) };
    let ty = lower.model.require(id).map_err(RenderError::Model)?;
    if ty.source.type_def == TypeDef::Primitive(Primitive::Str) {
        let bytes = field.name == "bytes" && field.array_len.is_none();
        return Ok(bytes && carrier.type_id == Some(id) && field.ty == FieldType::Slice);
    }
    if !naming::cow_string(lower.model, id)? {
        return Ok(false);
    }
    let FieldType::Named(child) = &field.ty else { return Ok(false) };
    let Some(inner) = lower.views.iter().find(|view| view.name == *child) else {
        return Ok(false);
    };
    let [bytes] = inner.fields.as_slice() else { return Ok(false) };
    let nested = field.name == "value" && field.array_len.is_none();
    Ok(nested && bytes.array_len.is_none() && bytes.ty == FieldType::Slice)
}

/// Emits the common conversion of sequence length and extent failures.
pub(crate) fn write_sequence_error(package: &mut Package) -> Result<(), RenderError> {
    let module = package.module(&[String::from("fixed")])?;
    if !module.locals.insert(String::from("sequence_error")) {
        return Ok(());
    }
    let output = &mut module.items;
    let failure = Reference::new(Root::Scale, &["sequence", "SequenceError"]);
    output.text("/// Converts a sequence prefix failure to the corresponding decoding failure.\npub(crate) const fn sequence_error(error: ")?;
    output.name(failure.clone())?;
    output.text(") -> DecodeError {\n    match error {\n        ")?;
    output.name(failure.clone())?;
    output.text("::MalformedLength(error) => DecodeError::Compact(error),\n        ")?;
    output.name(failure)?;
    output.text(
        "::UnexpectedEnd => DecodeError::Primitive(PrimitiveError::UnexpectedEnd),\n    }\n}\n",
    )
}

/// Emits the typed string prefix reader using the SCALE primitive.
pub(crate) fn write_reader(package: &mut Package) -> Result<(), RenderError> {
    write_sequence_error(package)?;
    let module = package.module(&[String::from("fixed")])?;
    if !module.locals.insert(String::from("text")) {
        return Ok(());
    }
    let output = &mut module.items;
    output.doc("", "///", "Reads the borrowed SCALE string and its suffix.")?;
    output
        .text("pub(crate) fn text(input: &[u8]) -> Result<(&str, &[u8]), DecodeError> {\n    ")?;
    output.name(Reference::new(Root::Scale, &["sequence", "decode_str"]))?;
    output.text("(input).map_err(|failure| match failure {\n        ")?;
    let error = Reference::new(Root::Scale, &["sequence", "StrError"]);
    output.name(error.clone())?;
    output.text("::MalformedSequence(error) => sequence_error(error),\n        ")?;
    output.name(error)?;
    output.text("::MalformedUtf8 => DecodeError::InvalidUtf8,\n    })\n}\n")
}
