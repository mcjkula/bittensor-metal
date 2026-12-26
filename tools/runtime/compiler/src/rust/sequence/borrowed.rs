//! The cursor items that borrow a SCALE byte sequence or string.

use metadata::registry::{Primitive, TypeDef};

use crate::header::Target;
use crate::header::layout::{FieldType, View};
use crate::model::{Model, Type};
use crate::rust::RenderError;
use crate::rust::import::{Reference, Root};
use crate::rust::sequence::output;

/// The admitted C representation of a borrowed item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Borrowed {
    /// A C sequence cursor over arbitrary bytes with the child's tag.
    Bytes(u32),
    /// A one-field C view holding a UTF-8 slice.
    Text,
}

impl Borrowed {
    /// Names the SCALE prefix reader of this item.
    pub fn reader(self) -> Reference {
        let name = match self {
            Self::Bytes(_) => "decode_bytes",
            Self::Text => "decode_str",
        };
        Reference::new(Root::Scale, &["sequence", name])
    }

    /// Names the error of the SCALE prefix reader.
    pub fn error(self) -> Reference {
        let name = match self {
            Self::Bytes(_) => "SequenceError",
            Self::Text => "StrError",
        };
        Reference::new(Root::Scale, &["sequence", name])
    }
}

/// Selects a prefix reader only where its result matches the admitted C output.
pub(crate) fn lower(
    model: &Model<'_>,
    target: &Target<'_>,
    cursor: &View,
    child: &Type<'_>,
) -> Result<Option<Borrowed>, RenderError> {
    let Some(name) = &cursor.item_value_type else { return Err(RenderError::Malformed) };
    let declaration =
        target.view_types.iter().find(|view| view.name == *name).ok_or(RenderError::Malformed)?;
    if child.recursive || declaration.type_id != Some(model.canonical_id(child.source.type_id)) {
        return Ok(None);
    }
    match child.source.type_def {
        TypeDef::Sequence(_) | TypeDef::Composite(_) | TypeDef::Tuple(_) => {
            let id = child.source.type_id;
            Ok(output::byte_cursor(model, target, id, declaration)?.map(Borrowed::Bytes))
        }
        TypeDef::Primitive(Primitive::Str) => {
            let [field] = declaration.fields.as_slice() else { return Ok(None) };
            if field.ty == FieldType::Slice && field.array_len.is_none() {
                Ok(Some(Borrowed::Text))
            } else {
                Ok(None)
            }
        }
        TypeDef::Array { len: _, ty: _ }
        | TypeDef::BitSequence(_)
        | TypeDef::Compact(_)
        | TypeDef::Primitive(_)
        | TypeDef::Variant(_) => Ok(None),
    }
}
