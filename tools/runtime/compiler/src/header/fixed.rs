//! The declarations of fixed size: the layouts of fixed types with a path and of pathless
//! fixed outputs, and the field of any fixed or compact scalar type.
use metadata::depth::Depth;
use metadata::registry::{Primitive, TypeDef, TypeId};

use crate::header::layout::{Field, FieldType, Scalar, Struct};
use crate::header::spelling::{self, Lowering};
use crate::header::{self, LowerError, OperationNames};
use crate::model::Type;
use crate::{cast, growth};

/// How far the lowering of one fixed type with a path has come.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mark {
    /// Not reached.
    Unseen,
    /// Its dependencies are being lowered.
    Visiting,
    /// Declared.
    Done,
}

/// Returns the bytes of an integer wider than eight bytes, which C holds as a byte array.
pub(crate) fn wide_bytes(primitive: Primitive) -> Option<u32> {
    match primitive {
        Primitive::U128 | Primitive::I128 | Primitive::U256 | Primitive::I256 => {
            primitive.encoded_len().and_then(|size| u32::try_from(size).ok())
        }
        Primitive::Bool
        | Primitive::Char
        | Primitive::Str
        | Primitive::U8
        | Primitive::U16
        | Primitive::U32
        | Primitive::U64
        | Primitive::I8
        | Primitive::I16
        | Primitive::I32
        | Primitive::I64 => None,
    }
}

/// Returns the field `name` of `field_type`, `length` values long.
fn named(name: &[u8], field_type: FieldType, length: Option<u32>) -> Result<Field, LowerError> {
    Ok(Field {
        name: spelling::field_identifier(name)?,
        ty: field_type,
        array_len: length,
        source: Some(spelling::text(name)),
    })
}

/// Returns the array length of a field of `array_len` elements: none for one.
const fn repeated(array_len: u32) -> Option<u32> {
    if array_len == 1 { None } else { Some(array_len) }
}

/// Returns the scalar of a pathless primitive `ty`.
pub(crate) const fn direct_scalar(ty: &Type<'_>) -> Option<Scalar> {
    if ty.has_path() {
        return None;
    }
    let TypeDef::Primitive(primitive) = ty.source.type_def else { return None };
    Scalar::of(primitive)
}

/// Returns the scalar of a pathless compact `ty` of a pathless scalar.
pub(crate) fn direct_compact_scalar(
    lowering: &Lowering<'_, '_>,
    ty: &Type<'_>,
) -> Result<Option<Scalar>, LowerError> {
    if !ty.path.is_empty() {
        return Ok(None);
    }
    let TypeDef::Compact(child) = ty.source.type_def else { return Ok(None) };
    let child = spelling::require(lowering, child)?;
    if !child.path.is_empty() {
        return Ok(None);
    }
    Ok(direct_scalar(child))
}

/// Returns the field `name` of `array_len` values of the fixed or compact scalar type `id`,
/// or `None` when a value occupies no byte.
/// Returns the field `name` of `array_len` values of the fixed or compact scalar type `id`, or
/// `None` when a value occupies no byte.
pub(crate) fn field(
    lowering: &Lowering<'_, '_>,
    id: TypeId,
    name: &[u8],
    array_len: u32,
) -> Result<Option<Field>, LowerError> {
    field_within(lowering, id, name, array_len, Depth::ROOT)
}

/// Returns [`field`] of `id`, nested `depth` below the declaration that holds it.
fn field_within(
    lowering: &Lowering<'_, '_>,
    id: TypeId,
    name: &[u8],
    array_len: u32,
    depth: Depth,
) -> Result<Option<Field>, LowerError> {
    let ty = spelling::require(lowering, id)?;
    if !spelling::carries_data(lowering, id)? {
        return Ok(None);
    }
    if ty.has_path() {
        return named(
            name,
            FieldType::Named(spelling::type_name(lowering, id)?),
            repeated(array_len),
        )
        .map(Some);
    }
    match ty.source.type_def {
        TypeDef::Compact(child) => field_within(
            lowering,
            child,
            name,
            array_len,
            depth.descend().map_err(spelling::too_deep)?,
        ),
        TypeDef::Primitive(primitive) => {
            if let Some(bytes) = wide_bytes(primitive) {
                let length = bytes.checked_mul(array_len).ok_or(LowerError::SizeOverflow)?;
                return named(name, FieldType::Scalar(Scalar::U8), Some(length)).map(Some);
            }
            let scalar = Scalar::of(primitive).ok_or(LowerError::Malformed)?;
            named(name, FieldType::Scalar(scalar), repeated(array_len)).map(Some)
        }
        TypeDef::Array { len, ty: child } => {
            let length = array_len.checked_mul(len).ok_or(LowerError::SizeOverflow)?;
            field_within(
                lowering,
                child,
                name,
                length,
                depth.descend().map_err(spelling::too_deep)?,
            )
        }
        TypeDef::Composite(_) | TypeDef::Tuple(_) => named(
            name,
            FieldType::Fields(definition_fields(
                lowering,
                ty,
                depth.descend().map_err(spelling::too_deep)?,
            )?),
            repeated(array_len),
        )
        .map(Some),
        TypeDef::Variant(_) | TypeDef::Sequence(_) | TypeDef::BitSequence(_) => {
            Err(LowerError::Malformed)
        }
    }
}

/// Returns the fields of a composite or tuple `ty`, one per field that carries data.
fn member_fields(
    lowering: &Lowering<'_, '_>,
    ty: &Type<'_>,
    depth: Depth,
) -> Result<Vec<Field>, LowerError> {
    let mut writer = Vec::new();
    match ty.source.type_def {
        TypeDef::Composite(fields) => {
            let count = fields.len();
            for (index, member) in fields.iter().enumerate() {
                let member = member.map_err(|_failure| LowerError::Malformed)?;
                let name = spelling::field_name(member.name, count, index);
                if let Some(value) = field_within(lowering, member.ty, &name, 1, depth)? {
                    growth::push(&mut writer, value, header::MAX_FIELDS)
                        .map_err(LowerError::Growth)?;
                }
            }
        }
        TypeDef::Tuple(items) => {
            for (index, item) in items.iter().enumerate() {
                let item = item.map_err(|_failure| LowerError::Malformed)?;
                let name = spelling::positional_name(index);
                if let Some(value) = field_within(lowering, item, &name, 1, depth)? {
                    growth::push(&mut writer, value, header::MAX_FIELDS)
                        .map_err(LowerError::Growth)?;
                }
            }
        }
        TypeDef::Variant(_)
        | TypeDef::Sequence(_)
        | TypeDef::Array { len: _, ty: _ }
        | TypeDef::Primitive(_)
        | TypeDef::Compact(_)
        | TypeDef::BitSequence(_) => return Err(LowerError::Malformed),
    }
    Ok(writer)
}

/// Returns the fields of the fixed declaration of `ty`.
fn definition_fields(
    lowering: &Lowering<'_, '_>,
    ty: &Type<'_>,
    depth: Depth,
) -> Result<Vec<Field>, LowerError> {
    match ty.source.type_def {
        TypeDef::Composite(_) | TypeDef::Tuple(_) => member_fields(lowering, ty, depth),
        TypeDef::Primitive(primitive) => {
            let (scalar, length) = match wide_bytes(primitive) {
                Some(bytes) => (Scalar::U8, Some(bytes)),
                None => (Scalar::of(primitive).ok_or(LowerError::Malformed)?, None),
            };
            let value = Field {
                name: String::from("value"),
                ty: FieldType::Scalar(scalar),
                array_len: length,
                source: Some(String::from("value")),
            };
            let mut writer = Vec::new();
            growth::push(&mut writer, value, header::MAX_FIELDS).map_err(LowerError::Growth)?;
            Ok(writer)
        }
        TypeDef::Array { len, ty: child } => {
            let value = field_within(lowering, child, b"value", len, depth)?
                .ok_or(LowerError::Malformed)?;
            let mut writer = Vec::new();
            growth::push(&mut writer, value, header::MAX_FIELDS).map_err(LowerError::Growth)?;
            Ok(writer)
        }
        TypeDef::Variant(_)
        | TypeDef::Sequence(_)
        | TypeDef::Compact(_)
        | TypeDef::BitSequence(_) => Err(LowerError::Malformed),
    }
}

/// Returns the fixed declarations: every fixed type with a path that carries data, after
/// the fixed types it holds, then the pathless fixed output of each operation that is not a
/// scalar.
pub(crate) fn types(
    lowering: &Lowering<'_, '_>,
    operations: &[OperationNames],
) -> Result<Vec<Struct>, LowerError> {
    let count = lowering.model.types.len();
    let mut states = growth::with_room(count, count).map_err(LowerError::Growth)?;
    states.resize(count, Mark::Unseen);
    let mut declarations = Vec::new();
    for (index, ty) in lowering.model.types.iter().enumerate() {
        if matches!(ty.fixed_size, None | Some(0)) || !ty.has_path() {
            continue;
        }
        type_definition(lowering, ty, index, &mut states, &mut declarations)?;
    }
    // reason: one entry of `operations` per operation of the model.
    for (operation, names) in lowering.model.operations.iter().zip(operations) {
        let Some(output_id) = operation.output() else { continue };
        let output = spelling::require(lowering, output_id)?;
        if matches!(output.fixed_size, None | Some(0))
            || output.has_path()
            || direct_scalar(output).is_some()
        {
            continue;
        }
        let ty = &names.output.as_ref().ok_or(LowerError::Malformed)?.ty;
        if declarations
            .iter()
            .any(|existing| existing.type_id == Some(output_id) && existing.name == *ty)
        {
            continue;
        }
        let value = field(lowering, output_id, b"value", 1)?.ok_or(LowerError::Malformed)?;
        let mut fields = Vec::new();
        growth::push(&mut fields, value, header::MAX_FIELDS).map_err(LowerError::Growth)?;
        let declaration = Struct {
            name: ty.clone(),
            fields,
            source: names.source.clone(),
            type_id: Some(output_id),
            type_index: Some(lowering.model.type_index(output_id).ok_or(LowerError::Malformed)?),
            view: None,
            is_input: false,
        };
        growth::push(&mut declarations, declaration, header::MAX_DECLARATIONS)
            .map_err(LowerError::Growth)?;
    }
    Ok(declarations)
}

/// Declares the fixed type with a path `ty`, the `index`-th of the model, after the fixed
/// types with a path it holds.
fn type_definition(
    lowering: &Lowering<'_, '_>,
    ty: &Type<'_>,
    index: usize,
    states: &mut [Mark],
    declarations: &mut Vec<Struct>,
) -> Result<(), LowerError> {
    let mark = states.get_mut(index).ok_or(LowerError::Malformed)?;
    match *mark {
        Mark::Done => return Ok(()),
        Mark::Visiting => return Err(LowerError::Malformed),
        Mark::Unseen => *mark = Mark::Visiting,
    }
    type_dependencies(lowering, ty, states, declarations)?;
    let declaration = Struct {
        name: spelling::type_name(lowering, ty.source.type_id)?,
        fields: definition_fields(lowering, ty, Depth::ROOT)?,
        source: spelling::rendered_path(&ty.path),
        type_id: Some(ty.source.type_id),
        type_index: Some(u32::try_from(index).map_err(|_overflow| LowerError::Malformed)?),
        view: None,
        is_input: false,
    };
    growth::push(declarations, declaration, header::MAX_DECLARATIONS)
        .map_err(LowerError::Growth)?;
    if let Some(state) = states.get_mut(index) {
        *state = Mark::Done;
    }
    Ok(())
}

/// Declares the fixed types with a path that the fields of `ty` hold.
fn type_dependencies(
    lowering: &Lowering<'_, '_>,
    ty: &Type<'_>,
    states: &mut [Mark],
    declarations: &mut Vec<Struct>,
) -> Result<(), LowerError> {
    match ty.source.type_def {
        TypeDef::Composite(fields) => {
            for field in &fields {
                let field = field.map_err(|_failure| LowerError::Malformed)?;
                dependency(lowering, field.ty, states, declarations)?;
            }
        }
        TypeDef::Tuple(items) => {
            for item in &items {
                let item = item.map_err(|_failure| LowerError::Malformed)?;
                dependency(lowering, item, states, declarations)?;
            }
        }
        TypeDef::Array { len: _, ty: child } => dependency(lowering, child, states, declarations)?,
        TypeDef::Primitive(_) => {}
        TypeDef::Variant(_)
        | TypeDef::Sequence(_)
        | TypeDef::Compact(_)
        | TypeDef::BitSequence(_) => return Err(LowerError::Malformed),
    }
    Ok(())
}

/// Declares the fixed type `id`, when it has a path, or the fixed types it holds.
fn dependency(
    lowering: &Lowering<'_, '_>,
    id: TypeId,
    states: &mut [Mark],
    declarations: &mut Vec<Struct>,
) -> Result<(), LowerError> {
    let child = spelling::require(lowering, id)?;
    match child.fixed_size {
        None => return Err(LowerError::Malformed),
        Some(0) => return Ok(()),
        Some(_) => {}
    }
    if child.has_path() {
        let owner = lowering.model.path_owner(id).ok_or(LowerError::Malformed)?;
        let index = cast::widen_u32_to_usize(owner.index);
        return type_definition(lowering, owner.value, index, states, declarations);
    }
    type_dependencies(lowering, child, states, declarations)
}
