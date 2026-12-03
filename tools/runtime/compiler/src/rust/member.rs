//! The upstream type of each member of a fixed layout, spelled as scale-info defines it, for the
//! doc comment of the field that holds it.
extern crate alloc;

use alloc::collections::BTreeMap;

use metadata::depth::Depth;
use metadata::registry::{Primitive, TypeDef, TypeId};

use crate::model::Model;
use crate::model::operation::Parameter;
use crate::names::FieldName;
use crate::rust::{self, RenderError, naming};
use crate::{cast, growth};

/// One member of a fixed type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member {
    /// The upstream type: a scale-info path, a primitive, or an array, compact or tuple of them.
    pub ty: String,
    /// The members of the anonymous struct the type lays out, by upstream name; empty when the
    /// type has a path or holds one scalar.
    pub members: BTreeMap<String, Self>,
}

/// Returns the members of the fixed type `id`, by upstream name: its fields, its tuple items,
/// or the type itself as `value`.
pub fn fields(
    model: &Model<'_>,
    id: TypeId,
    depth: Depth,
) -> Result<BTreeMap<String, Member>, RenderError> {
    let ty = model.type_by_id(id).ok_or(RenderError::Malformed)?;
    let mut output = BTreeMap::new();
    match ty.source.type_def {
        TypeDef::Composite(members) => {
            let count = members.len();
            for (index, member) in members.iter().enumerate() {
                let member = member.map_err(|_failure| RenderError::Malformed)?;
                let name = FieldName::new(member.name, cast::widen_u32_to_usize(count), index);
                let _: Option<Member> =
                    output.insert(format!("{name}"), held(model, member.ty, depth)?);
            }
        }
        TypeDef::Tuple(items) => {
            for (index, item) in items.iter().enumerate() {
                let item = item.map_err(|_failure| RenderError::Malformed)?;
                let name = FieldName::Position(index);
                let _: Option<Member> = output.insert(format!("{name}"), held(model, item, depth)?);
            }
        }
        TypeDef::Primitive(_) | TypeDef::Array { len: _, ty: _ } => {
            let _: Option<Member> = output.insert(String::from("value"), held(model, id, depth)?);
        }
        TypeDef::Variant(_)
        | TypeDef::Sequence(_)
        | TypeDef::Compact(_)
        | TypeDef::BitSequence(_) => return Err(RenderError::Malformed),
    }
    Ok(output)
}

/// Returns the `value` field of a fixed type carried at a position of the header.
pub fn carrier(model: &Model<'_>, id: TypeId) -> Result<BTreeMap<String, Member>, RenderError> {
    let value = held(model, id, Depth::ROOT)?;
    Ok(BTreeMap::from([(String::from("value"), value)]))
}

/// Returns the members of the arguments of a call, by upstream name: one per parameter.
pub fn parameters(
    model: &Model<'_>,
    parameters: &[Parameter<'_>],
) -> Result<BTreeMap<String, Member>, RenderError> {
    let mut output = BTreeMap::new();
    for (index, parameter) in parameters.iter().enumerate() {
        let name = match parameter.name {
            Some(name) => naming::text(name),
            None => format!("{}", FieldName::Position(index)),
        };
        let _: Option<Member> = output.insert(name, held(model, parameter.ty, Depth::ROOT)?);
    }
    Ok(output)
}

/// Returns the member of type `id`, `depth` below the layout that holds it.
fn held(model: &Model<'_>, id: TypeId, depth: Depth) -> Result<Member, RenderError> {
    let depth = depth.descend().map_err(rust::too_deep)?;
    let ty = spelled(model, id, depth)?;
    let members = match anonymous(model, id, depth)? {
        Some(inner) => fields(model, inner, depth)?,
        None => BTreeMap::new(),
    };
    Ok(Member { ty, members })
}

/// Returns the composite or tuple without a path that `id` lays out through its arrays, if it
/// lays out one.
fn anonymous(model: &Model<'_>, id: TypeId, depth: Depth) -> Result<Option<TypeId>, RenderError> {
    let ty = model.type_by_id(id).ok_or(RenderError::Malformed)?;
    if ty.has_path() {
        return Ok(None);
    }
    match ty.source.type_def {
        TypeDef::Composite(_) | TypeDef::Tuple(_) => Ok(Some(id)),
        TypeDef::Array { len: _, ty: child } | TypeDef::Compact(child) => {
            anonymous(model, child, depth.descend().map_err(rust::too_deep)?)
        }
        TypeDef::Primitive(_)
        | TypeDef::Variant(_)
        | TypeDef::Sequence(_)
        | TypeDef::BitSequence(_) => Ok(None),
    }
}

/// Returns the upstream spelling of the type `id`.
pub fn spelled(model: &Model<'_>, id: TypeId, depth: Depth) -> Result<String, RenderError> {
    let ty = model.type_by_id(id).ok_or(RenderError::Malformed)?;
    if !ty.path.is_empty() {
        let segments: Vec<String> = ty.path.iter().map(|segment| naming::text(segment)).collect();
        return Ok(segments.join("::"));
    }
    let depth = depth.descend().map_err(rust::too_deep)?;
    match ty.source.type_def {
        TypeDef::Primitive(primitive) => Ok(String::from(primitive_name(primitive))),
        TypeDef::Array { len, ty: child } => {
            Ok(format!("[{}; {len}]", spelled(model, child, depth)?))
        }
        TypeDef::Compact(child) => Ok(format!("Compact<{}>", spelled(model, child, depth)?)),
        TypeDef::Sequence(child) => Ok(format!("Vec<{}>", spelled(model, child, depth)?)),
        TypeDef::Tuple(items) => {
            let mut spellings = Vec::new();
            for item in items.iter() {
                let item = item.map_err(|_failure| RenderError::Malformed)?;
                let spelling = spelled(model, item, depth)?;
                growth::push(&mut spellings, spelling, rust::MAX_ITEMS)
                    .map_err(RenderError::Growth)?;
            }
            match spellings.as_slice() {
                [only] => Ok(format!("({only},)")),
                _ => Ok(format!("({})", spellings.join(", "))),
            }
        }
        TypeDef::Composite(_) | TypeDef::Variant(_) | TypeDef::BitSequence(_) => {
            Err(RenderError::Malformed)
        }
    }
}

/// Returns the Rust name of `primitive`.
const fn primitive_name(primitive: Primitive) -> &'static str {
    match primitive {
        Primitive::Bool => "bool",
        Primitive::Char => "char",
        Primitive::Str => "str",
        Primitive::U8 => "u8",
        Primitive::U16 => "u16",
        Primitive::U32 => "u32",
        Primitive::U64 => "u64",
        Primitive::U128 => "u128",
        Primitive::U256 => "u256",
        Primitive::I8 => "i8",
        Primitive::I16 => "i16",
        Primitive::I32 => "i32",
        Primitive::I64 => "i64",
        Primitive::I128 => "i128",
        Primitive::I256 => "i256",
    }
}
