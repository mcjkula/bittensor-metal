//! Whether a type has a value: a type that can only be built from itself has none.

use metadata::depth::Depth;
use metadata::registry::{TypeDef, TypeId};

use crate::model::{self, ModelError};
use crate::table::Table;

/// A type the walk is inside, and those around it.
#[derive(Debug, Clone, Copy)]
struct Inside<'outer> {
    /// The type.
    id: TypeId,
    /// The type this one is inside.
    previous: Option<&'outer Self>,
}

/// Returns whether `id` has a value. A type met again inside itself is taken to have none, so a
/// variant whose every alternative recurses has none, and one with a unit alternative has one.
pub fn has_value(types: &Table<'_, '_>, id: TypeId, depth: Depth) -> Result<bool, ModelError> {
    has_value_inside(types, id, depth, None)
}

/// Returns whether `id` has a value inside the types `ancestors`.
fn has_value_inside(
    types: &Table<'_, '_>,
    id: TypeId,
    depth: Depth,
    ancestors: Option<&Inside<'_>>,
) -> Result<bool, ModelError> {
    let mut previous = ancestors;
    // Bound: one type per nesting level, at most the metadata's depth budget.
    while let Some(entry) = previous {
        if entry.id == id {
            return Ok(false);
        }
        previous = entry.previous;
    }
    let current =
        if ancestors.is_some() { depth.descend().map_err(model::too_deep)? } else { depth };
    let inside = Inside { id, previous: ancestors };
    let ty = types.get(id).ok_or(ModelError::Malformed)?;
    match ty.source.type_def {
        TypeDef::Primitive(_) | TypeDef::Sequence(_) | TypeDef::BitSequence(_) => Ok(true),
        TypeDef::Compact(inner) => has_value_inside(types, inner, current, Some(&inside)),
        TypeDef::Array { len, ty: element } => {
            Ok(len == 0 || has_value_inside(types, element, current, Some(&inside))?)
        }
        TypeDef::Composite(fields) => {
            for field in &fields {
                if !has_value_inside(
                    types,
                    field.map_err(model::unreadable)?.ty,
                    current,
                    Some(&inside),
                )? {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        TypeDef::Tuple(items) => {
            for item in &items {
                if !has_value_inside(
                    types,
                    item.map_err(model::unreadable)?,
                    current,
                    Some(&inside),
                )? {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        TypeDef::Variant(variants) => {
            for variant in variants.iter() {
                let mut inhabited = true;
                for field in &variant.map_err(model::unreadable)?.fields {
                    let field = field.map_err(model::unreadable)?;
                    inhabited =
                        inhabited && has_value_inside(types, field.ty, current, Some(&inside))?;
                }
                if inhabited {
                    return Ok(true);
                }
            }
            Ok(false)
        }
    }
}
