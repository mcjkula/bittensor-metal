//! The declarations of dynamic size: the inputs an encoder reads and the views a decoder writes.
use metadata::registry::variant::{Variant, Variants};
use metadata::registry::{Primitive, TypeDef, TypeId};

use crate::growth;
use crate::header::layout::{Field, FieldType, PointerTarget, Scalar, Struct, View};
use crate::header::spelling::{self, Lowering};
use crate::header::view::{self, DynamicName, ViewStem};
use crate::header::{self, LowerError, OperationNames, fixed, input};
use crate::model::Type;
use crate::names::{self, Case};

/// Elements of the `storage` words of a sequence view.
const VIEW_STORAGE_WORDS: u32 = 4;

/// What a dynamic declaration serves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Role {
    /// An encoder reads it.
    Input,
    /// A decoder writes it.
    View,
}

/// The declaration whose fields are being lowered.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Owner<'owner> {
    /// Its name.
    pub name: &'owner DynamicName,
    /// Its upstream source.
    pub source: &'owner str,
    /// What it serves.
    pub role: Role,
}

/// One member of a declaration being lowered: its type and its name.
#[derive(Debug, Clone, Copy)]
struct Place<'place, 'owner> {
    /// The member's type.
    ty: TypeId,
    /// The member's name.
    name: &'place [u8],
    /// The declaration it belongs to.
    owner: &'place Owner<'owner>,
}

/// Returns the field `name` of type `ty`.
fn plain_field(name: &str, ty: FieldType, array_len: Option<u32>) -> Field {
    Field { name: String::from(name), ty, array_len, source: None }
}

/// Returns whether `existing` already declares `id`, whose type is `ty`, for `role`: a view
/// reuses any declaration of its type, and an input reuses an input declaration of a type with
/// a path or of a recursive type it does not lay out.
fn reusable(existing: &Struct, ty: &Type<'_>, id: TypeId, role: Role) -> bool {
    if existing.type_id != Some(id) {
        return false;
    }
    if role == Role::View {
        return true;
    }
    let opaque_recursion = ty.recursive && existing.fields.is_empty();
    existing.is_input && (!ty.path.is_empty() || opaque_recursion)
}

/// Returns whether `declarations` holds a declaration of `ty` named `name`.
fn declares(declarations: &[Struct], ty: TypeId, name: &str) -> bool {
    declarations
        .iter()
        .any(|declaration| declaration.type_id == Some(ty) && declaration.name == name)
}

/// Returns the field of an earlier alternative whose `ordinal`-th declaration of `ty` it names.
fn prior_field(
    alternatives: &[Field],
    declarations: &[Struct],
    ty: TypeId,
    ordinal: usize,
) -> Option<Field> {
    for alternative in alternatives {
        let FieldType::Fields(candidates) = &alternative.ty else { continue };
        let mut previous_ordinal: usize = 0;
        for candidate in candidates {
            let name = match &candidate.ty {
                FieldType::Named(name)
                | FieldType::Pointer { target: PointerTarget::Named(name), many: _ } => name,
                FieldType::Fields(_)
                | FieldType::Pointer { target: _, many: _ }
                | FieldType::Scalar(_)
                | FieldType::Size
                | FieldType::Slice
                | FieldType::UnionFields(_) => continue,
            };
            if !declares(declarations, ty, name) {
                continue;
            }
            if previous_ordinal == ordinal {
                return Some(candidate.clone());
            }
            previous_ordinal = previous_ordinal.saturating_add(1);
        }
    }
    None
}

/// Appends the declaration of `source_id` named `name`, or returns the declaration that
/// already lays it out.
pub(crate) fn append(
    lowering: &Lowering<'_, '_>,
    declarations: &mut Vec<Struct>,
    source_id: TypeId,
    name: DynamicName,
    source: &str,
    role: Role,
) -> Result<DynamicName, LowerError> {
    let id = lowering.model.canonical_id(source_id);
    if let Some(existing) = declarations.iter_mut().find(|existing| existing.name == name.ty) {
        if existing.type_id != Some(id) {
            let first = existing.type_id.ok_or(LowerError::Malformed)?;
            return Err(LowerError::DuplicateType { first, second: id });
        }
        if role == Role::Input {
            existing.is_input = true;
        }
        return Ok(DynamicName::of(existing));
    }
    let ty = spelling::require(lowering, source_id)?;
    if let Some(existing) = declarations.iter().find(|existing| reusable(existing, ty, id, role)) {
        return Ok(DynamicName::of(existing));
    }
    let type_index = lowering.model.type_index(id).ok_or(LowerError::Malformed)?;
    let placeholder = Struct {
        name: name.ty.clone(),
        fields: Vec::new(),
        source: String::from(source),
        type_id: Some(id),
        type_index: Some(type_index),
        view: None,
        is_input: role == Role::Input,
    };
    growth::push(declarations, placeholder, header::MAX_DECLARATIONS)
        .map_err(LowerError::Growth)?;
    let child_view = match role {
        Role::View => view::sequence_child_view_name(lowering, id, &name, declarations)?,
        Role::Input => None,
    };
    let owner = &Owner { name: &name, source, role };
    let (fields, resolved) = definition(lowering, declarations, id, owner, child_view.as_ref())?;
    let item_value_type = match resolved {
        Some(child) => Some(child.ty),
        None => child_view.map(|child| child.ty),
    };
    let view = name.view.as_ref().map(|value| View {
        base_pascal: value.base_pascal.clone(),
        base_snake: value.base_snake.clone(),
        item_type: value.item_type.clone(),
        next_function: value.next_function.clone(),
        item_value_type,
    });
    declarations.retain(|existing| existing.name != name.ty);
    let declaration = Struct {
        name: name.ty.clone(),
        fields,
        source: String::from(source),
        type_id: Some(id),
        type_index: Some(type_index),
        view,
        is_input: role == Role::Input,
    };
    growth::push(declarations, declaration, header::MAX_DECLARATIONS)
        .map_err(LowerError::Growth)?;
    Ok(name)
}

/// Returns the fields of the dynamic declaration of `id`, with the declaration its sequence
/// item resolved to.
fn definition(
    lowering: &Lowering<'_, '_>,
    declarations: &mut Vec<Struct>,
    id: TypeId,
    owner: &Owner<'_>,
    child_view: Option<&DynamicName>,
) -> Result<(Vec<Field>, Option<DynamicName>), LowerError> {
    let ty = spelling::require(lowering, id)?;
    let mut fields = Vec::new();
    if owner.role == Role::View && ty.recursive {
        let encoded = plain_field("encoded", FieldType::Slice, None);
        growth::push(&mut fields, encoded, header::MAX_FIELDS).map_err(LowerError::Growth)?;
        return Ok((fields, None));
    }
    let mut resolved = None;
    match ty.source.type_def {
        TypeDef::Primitive(primitive) => push_primitive_field(primitive, &mut fields)?,
        TypeDef::Compact(child) => {
            let place = Place { ty: child, name: b"value", owner };
            push_member(lowering, declarations, &place, &mut fields)?;
        }
        TypeDef::Sequence(child) => {
            resolved = sequence_fields(
                lowering,
                declarations,
                child,
                None,
                owner,
                child_view,
                &mut fields,
            )?;
        }
        TypeDef::Array { len, ty: child } => {
            resolved = sequence_fields(
                lowering,
                declarations,
                child,
                Some(len),
                owner,
                child_view,
                &mut fields,
            )?;
        }
        TypeDef::Composite(source_fields) => {
            let count = source_fields.len();
            for (index, member) in spelling::members(&source_fields)?.into_iter().enumerate() {
                let name = spelling::field_name(member.name, count, index);
                let place = Place { ty: member.ty, name: &name, owner };
                push_member(lowering, declarations, &place, &mut fields)?;
            }
        }
        TypeDef::Tuple(items) => {
            for (index, child) in items.iter().enumerate() {
                let name = spelling::positional_name(index);
                let place = Place { ty: child.map_err(spelling::unreadable)?, name: &name, owner };
                push_member(lowering, declarations, &place, &mut fields)?;
            }
        }
        TypeDef::Variant(variants) => {
            variant_fields(lowering, declarations, id, &variants, owner, &mut fields)?;
        }
        TypeDef::BitSequence(_) => {
            let length = plain_field("bit_length", FieldType::Scalar(Scalar::U32), None);
            growth::push(&mut fields, length, header::MAX_FIELDS).map_err(LowerError::Growth)?;
            let storage = plain_field("storage", FieldType::Slice, None);
            growth::push(&mut fields, storage, header::MAX_FIELDS).map_err(LowerError::Growth)?;
        }
    }
    Ok((fields, resolved))
}

/// Appends the sole field of a dynamic string or wide-integer carrier.
fn push_primitive_field(primitive: Primitive, fields: &mut Vec<Field>) -> Result<(), LowerError> {
    let field = if primitive == Primitive::Str {
        plain_field("bytes", FieldType::Slice, None)
    } else {
        let bytes = fixed::wide_bytes(primitive).ok_or(LowerError::Malformed)?;
        Field {
            name: String::from("value"),
            ty: FieldType::Scalar(Scalar::U8),
            array_len: Some(bytes),
            source: Some(String::from("value")),
        }
    };
    growth::push(fields, field, header::MAX_FIELDS).map_err(LowerError::Growth)
}

/// Appends the field `place` names, when its type carries data.
fn push_member(
    lowering: &Lowering<'_, '_>,
    declarations: &mut Vec<Struct>,
    place: &Place<'_, '_>,
    fields: &mut Vec<Field>,
) -> Result<(), LowerError> {
    if !spelling::carries_data(lowering, place.ty)? {
        return Ok(());
    }
    let lowered = field(lowering, declarations, place.ty, place.name, place.owner, None)?;
    growth::push(fields, lowered, header::MAX_FIELDS).map_err(LowerError::Growth)
}

/// Appends the fields of a sequence, or of an array of `len` elements, of `child`.
fn sequence_fields(
    lowering: &Lowering<'_, '_>,
    declarations: &mut Vec<Struct>,
    child: TypeId,
    len: Option<u32>,
    owner: &Owner<'_>,
    child_view: Option<&DynamicName>,
    fields: &mut Vec<Field>,
) -> Result<Option<DynamicName>, LowerError> {
    let resolved = match child_view {
        Some(child_name) => Some(append(
            lowering,
            declarations,
            child,
            child_name.clone(),
            owner.source,
            Role::View,
        )?),
        None => None,
    };
    let added = match (owner.role, len) {
        (Role::View, _) => [
            Some(plain_field("length", FieldType::Size, None)),
            Some(plain_field("storage", FieldType::Size, Some(VIEW_STORAGE_WORDS))),
        ],
        (Role::Input, None) => {
            let target = field_type_name(
                lowering,
                declarations,
                child,
                &owner.name.ty,
                b"Item",
                owner.source,
            )?;
            [
                Some(plain_field("values", FieldType::Pointer { target, many: true }, None)),
                Some(plain_field("length", FieldType::Size, None)),
            ]
        }
        (Role::Input, Some(len)) => {
            [Some(field(lowering, declarations, child, b"value", owner, Some(len))?), None]
        }
    };
    for field in added.into_iter().flatten() {
        growth::push(fields, field, header::MAX_FIELDS).map_err(LowerError::Growth)?;
    }
    Ok(resolved)
}

/// Appends the kind and the union of alternatives of the enum `id`.
fn variant_fields(
    lowering: &Lowering<'_, '_>,
    declarations: &mut Vec<Struct>,
    id: TypeId,
    variants: &Variants<'_>,
    owner: &Owner<'_>,
    fields: &mut Vec<Field>,
) -> Result<(), LowerError> {
    let kind = plain_field("kind", FieldType::Scalar(Scalar::U8), None);
    growth::push(fields, kind, header::MAX_FIELDS).map_err(LowerError::Growth)?;
    let mut alternatives = Vec::new();
    for variant in variants {
        let variant = variant.map_err(|_failure| LowerError::Malformed)?;
        let parent = match owner.role {
            Role::View => view::variant_parent_name(owner.name, variant.name)?,
            Role::Input => DynamicName::plain(format!(
                "{}{}",
                owner.name.ty,
                spelling::spell(variant.name, Case::Pascal)?
            )),
        };
        let payload = variant_payload(
            lowering,
            declarations,
            id,
            &variant,
            &Owner { name: &parent, source: owner.source, role: owner.role },
            &alternatives,
        )?;
        if payload.is_empty() {
            continue;
        }
        let alternative = Field {
            name: spelling::field_identifier(variant.name)?,
            ty: FieldType::Fields(payload),
            array_len: None,
            source: Some(spelling::text(variant.name)),
        };
        growth::push(&mut alternatives, alternative, header::MAX_FIELDS)
            .map_err(LowerError::Growth)?;
    }
    if !alternatives.is_empty() {
        let union = plain_field("value", FieldType::UnionFields(alternatives), None);
        growth::push(fields, union, header::MAX_FIELDS).map_err(LowerError::Growth)?;
    }
    Ok(())
}

/// Returns the payload fields of `variant` of the enum `id`, whose owner names the
/// alternative.
fn variant_payload(
    lowering: &Lowering<'_, '_>,
    declarations: &mut Vec<Struct>,
    id: TypeId,
    variant: &Variant<'_>,
    owner: &Owner<'_>,
    alternatives: &[Field],
) -> Result<Vec<Field>, LowerError> {
    let call_variant = owner.role == Role::Input && input::is_call_variant(lowering, id, variant)?;
    let members = spelling::members(&variant.fields)?;
    let count = variant.fields.len();
    let mut payload = Vec::new();
    for (index, member) in members.iter().enumerate() {
        if !spelling::carries_data(lowering, member.ty)? {
            continue;
        }
        let name = spelling::field_name(member.name, count, index);
        let ordinal = members.iter().take(index).filter(|earlier| earlier.ty == member.ty).count();
        let shared = owner.role == Role::Input && lowering.model.path_owner(member.ty).is_none();
        let ty = spelling::require(lowering, member.ty)?;
        let own_input = shared && call_variant && ty.fixed_size.is_none();
        let prior =
            if shared { prior_field(alternatives, declarations, member.ty, ordinal) } else { None };
        let lowered = match (own_input, prior) {
            (true, _) => {
                let input =
                    input::append_input_declaration(lowering, declarations, member.ty, ordinal)?;
                named_dynamic_field(ty, &name, &input.ty, None, Role::Input)?
            }
            (false, Some(prior)) => Field {
                name: spelling::field_identifier(&name)?,
                ty: prior.ty,
                array_len: prior.array_len,
                source: Some(spelling::text(&name)),
            },
            (false, None) => field(lowering, declarations, member.ty, &name, owner, None)?,
        };
        growth::push(&mut payload, lowered, header::MAX_FIELDS).map_err(LowerError::Growth)?;
    }
    Ok(payload)
}

/// Returns the field `source_name` of type `id` inside the declaration `owner`.
pub(crate) fn field(
    lowering: &Lowering<'_, '_>,
    declarations: &mut Vec<Struct>,
    id: TypeId,
    source_name: &[u8],
    owner: &Owner<'_>,
    array_len: Option<u32>,
) -> Result<Field, LowerError> {
    let ty = spelling::require(lowering, id)?;
    let direct = ty.fixed_size.is_some()
        || (owner.role == Role::Input && fixed::direct_compact_scalar(lowering, ty)?.is_some());
    if direct && !ty.recursive {
        return fixed::field(lowering, id, source_name, array_len.unwrap_or(1))?
            .ok_or(LowerError::Malformed);
    }
    let name = match owner.role {
        Role::View => {
            let name = if lowering.model.path_owner(id).is_some() {
                view::path_view_name(lowering, id, declarations)?
            } else {
                view::nested_view_name(lowering, id, owner.name, source_name, declarations)?
            };
            append(lowering, declarations, id, name, owner.source, Role::View)?
        }
        Role::Input => {
            match field_type_name(
                lowering,
                declarations,
                id,
                &owner.name.ty,
                source_name,
                owner.source,
            )? {
                PointerTarget::Named(name) => DynamicName::plain(name),
                PointerTarget::Scalar(_) | PointerTarget::Void => {
                    return Err(LowerError::Malformed);
                }
            }
        }
    };
    named_dynamic_field(ty, source_name, &name.ty, array_len, owner.role)
}

/// Returns what a pointer to an element `id` of the parent `parent_name` points at.
pub(crate) fn field_type_name(
    lowering: &Lowering<'_, '_>,
    declarations: &mut Vec<Struct>,
    id: TypeId,
    parent_name: &str,
    segment: &[u8],
    source: &str,
) -> Result<PointerTarget, LowerError> {
    let ty = spelling::require(lowering, id)?;
    if ty.fixed_size == Some(0) {
        return Ok(PointerTarget::Void);
    }
    if let Some(scalar) = fixed::direct_compact_scalar(lowering, ty)? {
        return Ok(PointerTarget::Scalar(scalar));
    }
    if let (Some(_), TypeDef::Primitive(primitive)) = (ty.fixed_size, ty.source.type_def)
        && let Some(scalar) = Scalar::of(primitive)
    {
        return Ok(PointerTarget::Scalar(scalar));
    }
    if let Some(path_owner) = lowering.model.path_owner(id) {
        let name = spelling::type_name(lowering, path_owner.value.source.type_id)?;
        if path_owner.value.fixed_size.is_some() {
            return Ok(PointerTarget::Named(name));
        }
        let resolved = append(
            lowering,
            declarations,
            path_owner.value.source.type_id,
            DynamicName::plain(name),
            &spelling::rendered_path(&path_owner.value.path),
            Role::Input,
        )?;
        return Ok(PointerTarget::Named(resolved.ty));
    }
    let pascal = spelling::spell(segment, Case::Pascal)?;
    let name = match names::banned_stem(pascal.as_bytes()) {
        None => format!("{parent_name}{pascal}"),
        Some(stem_bytes) => {
            let stem = core::str::from_utf8(stem_bytes).unwrap_or("");
            let candidate = format!("{parent_name}{stem}");
            let occupied = declarations
                .iter()
                .any(|existing| existing.name == candidate && existing.type_id != Some(id));
            if !occupied && names::banned_stem(candidate.as_bytes()).is_none() {
                candidate
            } else {
                format!("{candidate}{}", spelling::kind_noun(&ty.source.type_def))
            }
        }
    };
    let resolved =
        append(lowering, declarations, id, DynamicName::plain(name), source, Role::Input)?;
    Ok(PointerTarget::Named(resolved.ty))
}

/// Returns the views of every dynamic output, naming each operation's decoded type.
pub(crate) fn view_types(
    lowering: &Lowering<'_, '_>,
    operations: &mut [OperationNames],
) -> Result<Vec<Struct>, LowerError> {
    let mut declarations = Vec::new();
    // reason: one entry of `operations` per operation of the model.
    for (operation, names) in lowering.model.operations.iter().zip(operations.iter_mut()) {
        let Some(output_id) = operation.output() else { continue };
        let output = spelling::require(lowering, output_id)?;
        if output.fixed_size.is_some() {
            continue;
        }
        let (name, source) = if let Some(owner) = lowering.model.path_owner(output_id) {
            (
                view::path_view_name(lowering, output_id, &declarations)?,
                spelling::rendered_path(&owner.value.path),
            )
        } else {
            let base = ViewStem {
                pascal: spelling::operation_type_base(lowering, &operation.name)?,
                snake: spelling::operation_function_base(lowering, &operation.name)?,
                terminal: operation.name.operation,
            };
            let name = view::name(lowering, output_id, base, &declarations)?;
            (name, names.source.clone())
        };
        let resolved = append(lowering, &mut declarations, output_id, name, &source, Role::View)?;
        names.output.as_mut().ok_or(LowerError::Malformed)?.ty = resolved.ty;
    }
    Ok(declarations)
}

/// Returns the field `source_name` that names the declaration `name` of the type `ty`; an input
/// points at a recursive or uninhabited declaration.
pub(crate) fn named_dynamic_field(
    ty: &Type<'_>,
    source_name: &[u8],
    name: &str,
    array_len: Option<u32>,
    role: Role,
) -> Result<Field, LowerError> {
    let named = if role == Role::Input && (ty.recursive || !ty.inhabited) {
        FieldType::Pointer { target: PointerTarget::Named(String::from(name)), many: false }
    } else {
        FieldType::Named(String::from(name))
    };
    Ok(Field {
        name: spelling::field_identifier(source_name)?,
        ty: named,
        array_len,
        source: Some(spelling::text(source_name)),
    })
}
