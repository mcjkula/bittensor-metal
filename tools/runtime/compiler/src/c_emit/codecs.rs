//! Static-dispatch SCALE codec generation (`c/src/encode.rs`, `c/src/decode.rs`,
//! `c/src/skip.rs`) with zero runtime dispatch tables and exact `Depth` edge preservation.

extern crate alloc;

use alloc::collections::BTreeSet;
use core::fmt::Write as _;

use bittensor_metadata::depth::Depth;
use bittensor_metadata::registry::{Primitive, TypeDef, TypeId};

use crate::c_emit::carriers::RenderedCarriers;
use crate::c_emit::{self, EmitError};
use crate::header::lowering::{Carrier, ExtensionInputMode, OperationPlan, StorageKeyPassing};
use crate::header::naming::Role;
use crate::header::{Target, builtins};
use crate::model::Model;
use crate::model::operation::OperationDefinition;
use crate::names::{self, FieldName};

mod decode_emit;
mod encode_emit;
mod skip_emit;

/// Generated contents of `encode.rs`, `decode.rs`, and `skip.rs`.
pub(crate) struct RenderedCodecs {
    /// Complete source of `c/src/encode.rs`.
    pub encode: String,
    /// Complete source of `c/src/decode.rs`.
    pub decode: String,
    /// Complete source of `c/src/skip.rs`.
    pub skip: String,
}

/// Decomposed target integer of a `Compact<T>` type.
pub(crate) struct CompactTarget {
    /// Number of scale-info edges from the `Compact` down to the unsigned integer leaf.
    pub edges: u8,
    /// Rust field path from the unwrapped C carrier down to the leaf integer (e.g. `["value"]`).
    pub field_chain: Vec<String>,
    /// Underlying unsigned primitive, or `None` for zero-sized `Compact<()>`.
    pub primitive: Option<Primitive>,
}

/// Renders `encode.rs`, `decode.rs`, and `skip.rs` for all reachable types of `model`.
pub(crate) fn render(
    model: &Model<'_>,
    target: &Target<'_>,
    carriers: &RenderedCarriers,
) -> Result<RenderedCodecs, EmitError> {
    let encode_ids = collect_encode_ids(model, target)?;
    let decode_ids = collect_decode_ids(model, target)?;
    let skip_ids = collect_skip_ids(model, target)?;
    let encode = encode_emit::render(model, target, carriers, &encode_ids)?;
    let decode = decode_emit::render(model, target, carriers, &decode_ids)?;
    let skip = skip_emit::render(model, target, &skip_ids)?;
    Ok(RenderedCodecs { encode, decode, skip })
}

/// Returns the Rust type expression matching the C carrier of `id` in `role` inside codec
/// functions (`*const T` for encode, `*mut T` for decode).
pub(crate) fn codec_rust_type(
    model: &Model<'_>,
    target: &Target<'_>,
    id: TypeId,
    role: Role,
) -> Result<String, EmitError> {
    if builtins::is_raw_byte_sequence(model, id).map_err(|_err| EmitError::Malformed)?
        || builtins::is_string_type(model, id).map_err(|_err| EmitError::Malformed)?
    {
        return Ok(String::from("bittensor_c::slice::Slice"));
    }
    let (unwrapped, _) =
        builtins::unwrap_transparent(model, id).map_err(|_err| EmitError::Malformed)?;
    let canonical = model.canonical_id(unwrapped);
    let ty = model.type_by_id(canonical).ok_or(EmitError::Malformed)?;
    if ty.fixed_size == Some(0) {
        return Ok(String::from("()"));
    }
    if let Some(builtin) = builtins::match_builtin(model, canonical) {
        return Ok(String::from(builtin.rust_path()));
    }
    if let TypeDef::Primitive(primitive) = ty.source.type_def {
        return Ok(primitive_rust_type(primitive));
    }
    let carrier = match target.catalog.carriers().get(&(canonical, role)) {
        Some(found) => found,
        None => {
            target.catalog.carriers().get(&(canonical, Role::Input)).ok_or(EmitError::Malformed)?
        }
    };
    Ok(carrier_rust_type(carrier))
}

/// Converts a [`Carrier`] into its Rust type expression for codec signatures.
pub(crate) fn carrier_rust_type(carrier: &Carrier) -> String {
    let mut lengths = Vec::new();
    let mut current = carrier;
    // Bound: every `Carrier::Array` strictly descends one boxed layer.
    while let Carrier::Array { elem, len } = current {
        lengths.push(*len);
        current = elem;
    }
    let mut text = match current {
        Carrier::Unit => String::from("()"),
        Carrier::Scalar(scalar) => String::from(scalar.rust_name()),
        Carrier::Slice => String::from("bittensor_c::slice::Slice"),
        Carrier::Builtin(builtin) => String::from(builtin.rust_path()),
        Carrier::Wide(primitive) => primitive_rust_type(*primitive),
        Carrier::UnitEnum(name) | Carrier::Struct(name) | Carrier::Pointer(name) => {
            format!("crate::types::{name}")
        }
        Carrier::Array { elem: _, len: _ } => String::new(),
    };
    for len in lengths.into_iter().rev() {
        text = format!("[{text}; {len}]");
    }
    text
}

/// Converts a `Primitive` into its Rust type expression.
pub(crate) fn primitive_rust_type(primitive: Primitive) -> String {
    match primitive {
        Primitive::Bool | Primitive::U8 => String::from("u8"),
        Primitive::U16 => String::from("u16"),
        Primitive::Char | Primitive::U32 => String::from("u32"),
        Primitive::U64 => String::from("u64"),
        Primitive::I8 => String::from("i8"),
        Primitive::I16 => String::from("i16"),
        Primitive::I32 => String::from("i32"),
        Primitive::I64 => String::from("i64"),
        Primitive::Str => String::from("bittensor_c::slice::Slice"),
        Primitive::U128 => String::from("bittensor_c::scale::U128"),
        Primitive::I128 => String::from("bittensor_c::scale::I128"),
        Primitive::U256 => String::from("bittensor_c::scale::U256"),
        Primitive::I256 => String::from("bittensor_c::scale::I256"),
    }
}

/// Returns whether a field of type `id` is held behind a `*const T` pointer inside `Role::Input`
/// structs (cycle-breaking pointer targets).
pub(crate) fn is_pointer_field(model: &Model<'_>, target: &Target<'_>, id: TypeId) -> bool {
    let Ok(false) = builtins::is_raw_byte_sequence(model, id) else { return false };
    let Ok(false) = builtins::is_string_type(model, id) else { return false };
    let Ok((unwrapped, _)) = builtins::unwrap_transparent(model, id) else { return false };
    let canonical = model.canonical_id(unwrapped);
    target.catalog.pointer_targets().contains(&canonical)
}

/// Returns whether `id` (after unwrapping transparent containers and `Compact`) is an inline C
/// `Carrier::Array` in `role`, and if so returns its standalone wrapper field name (`"bytes"` or
/// `"items"`).
pub(crate) fn standalone_array_field(
    model: &Model<'_>,
    target: &Target<'_>,
    id: TypeId,
    role: Role,
) -> Option<&'static str> {
    if builtins::is_raw_byte_sequence(model, id).ok()?
        || builtins::is_string_type(model, id).ok()?
    {
        return None;
    }
    let (unwrapped, _) = builtins::unwrap_transparent(model, id).ok()?;
    let canonical = model.canonical_id(unwrapped);
    let carrier = match target.catalog.carriers().get(&(canonical, role)) {
        Some(found) => found,
        None => target.catalog.carriers().get(&(canonical, Role::Input))?,
    };
    let Carrier::Array { elem, len: _ } = carrier else { return None };
    if matches!(elem.as_ref(), Carrier::Scalar(crate::header::layout::Scalar::U8)) {
        Some("bytes")
    } else {
        Some("items")
    }
}

/// Walks from a `Compact(inner)` type through any single-field newtype composites down to its
/// unsigned integer leaf, recording exact scale-info edge depth and Rust field chain.
pub(crate) fn trace_compact_leaf(
    model: &Model<'_>,
    inner: TypeId,
) -> Result<CompactTarget, EmitError> {
    let mut current = inner;
    let mut edges: u8 = 1;
    let mut field_chain = Vec::new();
    let mut depth = Depth::ROOT;
    // Bound: `depth.descend()` succeeds at most `MAX_TYPE_NESTING` times.
    loop {
        let canonical = model.canonical_id(current);
        let ty = model.type_by_id(canonical).ok_or(EmitError::Malformed)?;
        if ty.fixed_size == Some(0) {
            return Ok(CompactTarget { edges, field_chain, primitive: None });
        }
        if let Some(builtin) = builtins::match_builtin(model, canonical) {
            return compact_builtin_leaf(builtin, edges, field_chain);
        }
        match ty.source.type_def {
            TypeDef::Primitive(primitive)
                if matches!(
                    primitive,
                    Primitive::U8
                        | Primitive::U16
                        | Primitive::U32
                        | Primitive::U64
                        | Primitive::U128
                ) =>
            {
                return Ok(CompactTarget { edges, field_chain, primitive: Some(primitive) });
            }
            TypeDef::Composite(fields) => {
                let (ident, next_ty) = sole_composite_step(model, &fields)?;
                field_chain.push(ident);
                depth = depth.descend().map_err(|_err| EmitError::Malformed)?;
                edges = edges.saturating_add(1);
                current = next_ty;
            }
            TypeDef::Tuple(items) => {
                let next_ty = sole_tuple_step(model, &items)?;
                field_chain.push(String::from("value"));
                depth = depth.descend().map_err(|_err| EmitError::Malformed)?;
                edges = edges.saturating_add(1);
                current = next_ty;
            }
            TypeDef::Compact(_)
            | TypeDef::Variant(_)
            | TypeDef::Sequence(_)
            | TypeDef::Array { len: _, ty: _ }
            | TypeDef::Primitive(_)
            | TypeDef::BitSequence(_) => return Err(EmitError::Malformed),
        }
    }
}

/// Resolves a compact-wrapped base builtin (`NetUid` / `NetUidStorageIndex`).
fn compact_builtin_leaf(
    builtin: builtins::Builtin,
    edges: u8,
    mut field_chain: Vec<String>,
) -> Result<CompactTarget, EmitError> {
    match builtin {
        builtins::Builtin::NetUid | builtins::Builtin::NetUidStorageIndex => {
            field_chain.push(String::from("value"));
            Ok(CompactTarget {
                edges: edges.saturating_add(1),
                field_chain,
                primitive: Some(Primitive::U16),
            })
        }
        builtins::Builtin::AccountId32
        | builtins::Builtin::H160
        | builtins::Builtin::H256
        | builtins::Builtin::U256
        | builtins::Builtin::Era => Err(EmitError::Malformed),
    }
}

/// Returns `(rust_field_name, field_type_id)` for a single-field data-carrying composite.
fn sole_composite_step(
    model: &Model<'_>,
    fields: &bittensor_metadata::registry::field::Fields<'_>,
) -> Result<(String, TypeId), EmitError> {
    let mut found = None;
    for field in fields {
        let field = field.map_err(|_err| EmitError::Malformed)?;
        if !model.type_carries_data(field.ty).map_err(|_err| EmitError::Malformed)? {
            continue;
        }
        if found.is_some() {
            return Err(EmitError::Malformed);
        }
        found = Some(field);
    }
    let sole = found.ok_or(EmitError::Malformed)?;
    let c_name = match sole.name {
        Some(bytes) => names::c_field_identifier(bytes).map_err(|_err| EmitError::Malformed)?,
        None => String::from("value"),
    };
    Ok((c_emit::rust_field_ident(&c_name), sole.ty))
}

/// Returns the sole data-carrying item type of a tuple.
fn sole_tuple_step(
    model: &Model<'_>,
    items: &bittensor_metadata::registry::TypeIds<'_>,
) -> Result<TypeId, EmitError> {
    let mut found = None;
    for item in items {
        let item_id = item.map_err(|_err| EmitError::Malformed)?;
        if !model.type_carries_data(item_id).map_err(|_err| EmitError::Malformed)? {
            continue;
        }
        if found.is_some() {
            return Err(EmitError::Malformed);
        }
        found = Some(item_id);
    }
    found.ok_or(EmitError::Malformed)
}

/// Formats `field_chain` as a dot-separated suffix (e.g. `".value"` or `""`).
pub(crate) fn field_chain_suffix(chain: &[String]) -> Result<String, EmitError> {
    let mut output = String::new();
    for segment in chain {
        write!(output, ".{segment}")?;
    }
    Ok(output)
}

/// Returns the Rust field names of the data-carrying fields in `fields`.
pub(crate) fn carried_field_names(
    model: &Model<'_>,
    fields: &bittensor_metadata::registry::field::Fields<'_>,
) -> Result<Vec<(String, TypeId)>, EmitError> {
    let mut raw = Vec::new();
    for field in fields {
        let field = field.map_err(|_err| EmitError::Malformed)?;
        if model.type_carries_data(field.ty).map_err(|_err| EmitError::Malformed)? {
            raw.push((field.name, field.ty));
        }
    }
    let count = raw.len();
    let mut output = Vec::with_capacity(count);
    for (position, (name, ty)) in raw.into_iter().enumerate() {
        let c_name = match name {
            Some(bytes) => names::c_field_identifier(bytes).map_err(|_err| EmitError::Malformed)?,
            None => format!("{}", FieldName::new(None, count, position)),
        };
        output.push((c_emit::rust_field_ident(&c_name), ty));
    }
    Ok(output)
}

/// Collects all `TypeId`s reachable from any input encoder.
fn collect_encode_ids(
    model: &Model<'_>,
    target: &Target<'_>,
) -> Result<BTreeSet<TypeId>, EmitError> {
    let mut seeds = vec![model.outer_call];
    for plan in target.catalog.operations() {
        push_operation_encode_seeds(plan, &mut seeds);
    }
    expand_closure(model, seeds, ClosureMode::Encode)
}

/// Appends encode root `TypeId`s of one [`OperationPlan`] into `seeds`.
fn push_operation_encode_seeds(plan: &OperationPlan, seeds: &mut Vec<TypeId>) {
    match plan {
        OperationPlan::Call {
            args_fields,
            indices: _,
            encode_fn: _,
            args_struct: _,
            fixed_size: _,
        }
        | OperationPlan::RuntimeApi {
            input_fields: args_fields,
            encode_fn: _,
            input_struct: _,
            decode_fn: _,
            output_ty: _,
            output_c_type: _,
        }
        | OperationPlan::ViewFunction {
            input_fields: args_fields,
            encode_fn: _,
            input_struct: _,
            decode_fn: _,
            output_ty: _,
            output_c_type: _,
            operation_index: _,
        } => {
            for field in args_fields {
                seeds.push(field.ty);
            }
        }
        OperationPlan::Storage {
            key_passing,
            key_params,
            prefix: _,
            hashers: _,
            encode_fn: _,
            decode_fn: _,
            output_ty: _,
            output_c_type: _,
        } => push_storage_seeds(key_params, key_passing, seeds),
        OperationPlan::Extension {
            input_mode,
            explicit_ty,
            implicit_ty,
            encode_fn: _,
            ext_field_name: _,
            implicit_version: _,
            operation_index: _,
        } => push_extension_seeds(*explicit_ty, *implicit_ty, input_mode, seeds),
        OperationPlan::Constant {
            decode_fn: _,
            output_ty: _,
            output_c_type: _,
            operation_index: _,
        }
        | OperationPlan::CustomValue {
            decode_fn: _,
            output_ty: _,
            output_c_type: _,
            operation_index: _,
        }
        | OperationPlan::Event { decode_fn: _, output_ty: _, output_c_type: _ }
        | OperationPlan::PalletError { decode_fn: _, output_ty: _, output_c_type: _ }
        | OperationPlan::Extrinsic { operation_index: _ } => {}
    }
}

/// Appends storage key `TypeId`s into `seeds`.
fn push_storage_seeds(
    key_params: &[TypeId],
    key_passing: &StorageKeyPassing,
    seeds: &mut Vec<TypeId>,
) {
    seeds.extend_from_slice(key_params);
    match key_passing {
        StorageKeyPassing::Empty => {}
        StorageKeyPassing::Direct { ty, c_type: _ } => seeds.push(*ty),
        StorageKeyPassing::Struct { fields, name: _ } => {
            for field in fields {
                seeds.push(field.ty);
            }
        }
    }
}

/// Appends extension unwrapped explicit and implicit `TypeId`s into `seeds`.
fn push_extension_seeds(
    _explicit_ty: TypeId,
    _implicit_ty: TypeId,
    input_mode: &ExtensionInputMode,
    seeds: &mut Vec<TypeId>,
) {
    match input_mode {
        ExtensionInputMode::Empty => {}
        ExtensionInputMode::DirectExplicit { ty, c_type: _, edges: _ }
        | ExtensionInputMode::DirectImplicit { ty, c_type: _ } => seeds.push(*ty),
        ExtensionInputMode::Pair {
            explicit_ty: pair_exp,
            implicit_ty: pair_imp,
            struct_name: _,
            explicit_field: _,
            explicit_edges: _,
            implicit_field: _,
        } => {
            seeds.push(*pair_exp);
            seeds.push(*pair_imp);
        }
    }
}

/// Collects all `TypeId`s reachable from decoded outputs and cursor element codecs (stopping at
/// recursive types, whose decoded View only calls `skip`).
fn collect_decode_ids(
    model: &Model<'_>,
    target: &Target<'_>,
) -> Result<BTreeSet<TypeId>, EmitError> {
    let mut seeds = Vec::new();
    for cursor in target.catalog.cursors() {
        for codec in &cursor.codecs {
            seeds.push(codec.elem_ty);
        }
    }
    for plan in target.catalog.operations() {
        if let Some(output_ty) = operation_output_ty(plan) {
            seeds.push(output_ty);
        }
    }
    expand_closure(model, seeds, ClosureMode::DecodeView)
}

/// Returns the output `TypeId` of `plan`, if it decodes one.
const fn operation_output_ty(plan: &OperationPlan) -> Option<TypeId> {
    match plan {
        OperationPlan::Storage {
            output_ty,
            prefix: _,
            hashers: _,
            key_params: _,
            key_passing: _,
            encode_fn: _,
            decode_fn: _,
            output_c_type: _,
        }
        | OperationPlan::Constant {
            output_ty,
            decode_fn: _,
            output_c_type: _,
            operation_index: _,
        }
        | OperationPlan::CustomValue {
            output_ty,
            decode_fn: _,
            output_c_type: _,
            operation_index: _,
        }
        | OperationPlan::Event { output_ty, decode_fn: _, output_c_type: _ }
        | OperationPlan::PalletError { output_ty, decode_fn: _, output_c_type: _ }
        | OperationPlan::RuntimeApi {
            output_ty,
            encode_fn: _,
            input_struct: _,
            input_fields: _,
            decode_fn: _,
            output_c_type: _,
        }
        | OperationPlan::ViewFunction {
            output_ty,
            encode_fn: _,
            input_struct: _,
            input_fields: _,
            decode_fn: _,
            output_c_type: _,
            operation_index: _,
        } => Some(*output_ty),
        OperationPlan::Call {
            indices: _,
            encode_fn: _,
            args_struct: _,
            args_fields: _,
            fixed_size: _,
        }
        | OperationPlan::Extension {
            encode_fn: _,
            ext_field_name: _,
            input_mode: _,
            explicit_ty: _,
            implicit_ty: _,
            implicit_version: _,
            operation_index: _,
        }
        | OperationPlan::Extrinsic { operation_index: _ } => None,
    }
}

/// Collects all `TypeId`s needed by `skip.rs` (all decoded outputs + extrinsic address, signature,
/// extension explicit types, and outer call).
fn collect_skip_ids(model: &Model<'_>, target: &Target<'_>) -> Result<BTreeSet<TypeId>, EmitError> {
    let mut seeds = vec![model.outer_call];
    for cursor in target.catalog.cursors() {
        for codec in &cursor.codecs {
            seeds.push(codec.elem_ty);
        }
    }
    for operation in &model.operations {
        if let Some(output) = operation.output() {
            seeds.push(output);
        }
        match &operation.definition {
            OperationDefinition::Extrinsic { parameters, supported_versions: _, tags: _ } => {
                for param in parameters {
                    seeds.push(param.ty);
                }
            }
            OperationDefinition::Extension { parameters, implicit_version: _ } => {
                if let Some(explicit) = parameters.first() {
                    seeds.push(explicit.ty);
                }
            }
            OperationDefinition::Call { indices: _, parameters: _ }
            | OperationDefinition::Constant { output: _, value: _ }
            | OperationDefinition::CustomValue { output: _, value: _ }
            | OperationDefinition::Event { output: _ }
            | OperationDefinition::PalletError { output: _ }
            | OperationDefinition::RuntimeApi { parameters: _, output: _ }
            | OperationDefinition::Storage { parameters: _, output: _, prefix: _, hashers: _ }
            | OperationDefinition::ViewFunction { parameters: _, output: _, query_id: _ } => {}
        }
    }
    expand_closure(model, seeds, ClosureMode::Skip)
}

/// Whether transitive reachability walks into recursive types' children and sequence elements.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ClosureMode {
    /// Walk children actually called by `encode_type_<id>`.
    Encode,
    /// Stop at recursive types and non-byte sequences (decoded via cursor / `skip`).
    DecodeView,
    /// Walk children actually called by `skip_type_<id>`.
    Skip,
}

/// Expands `seeds` into its transitive `TypeId` closure.
fn expand_closure(
    model: &Model<'_>,
    mut pending: Vec<TypeId>,
    mode: ClosureMode,
) -> Result<BTreeSet<TypeId>, EmitError> {
    let mut visited = BTreeSet::new();
    let mut children = Vec::new();
    // Bound: each `TypeId` in `model` is inserted into `visited` at most once.
    while let Some(id) = pending.pop() {
        if !visited.insert(id) {
            continue;
        }
        let ty = model.type_by_id(id).ok_or(EmitError::Malformed)?;
        if stops_walk(model, id, ty, mode)? {
            continue;
        }
        if let Some(inner) = builtins::transparent_container_inner(model, id) {
            if mode == ClosureMode::Skip
                || model.type_carries_data(inner).map_err(|_err| EmitError::Malformed)?
            {
                pending.push(inner);
            }
            continue;
        }
        let canonical = model.canonical_id(id);
        if canonical != id {
            pending.push(canonical);
            continue;
        }
        children.clear();
        crate::model::analysis::definition_children(&ty.source.type_def, &mut children)
            .map_err(|_err| EmitError::Malformed)?;
        for &child in &children {
            if mode != ClosureMode::Skip
                && !model.type_carries_data(child).map_err(|_err| EmitError::Malformed)?
            {
                continue;
            }
            pending.push(child);
        }
    }
    Ok(visited)
}

/// Returns whether reachability in `mode` handles `id` directly without calling child codecs.
fn stops_walk(
    model: &Model<'_>,
    id: TypeId,
    ty: &crate::model::Type<'_>,
    mode: ClosureMode,
) -> Result<bool, EmitError> {
    if ty.fixed_size == Some(0) {
        return Ok(true);
    }
    if matches!(ty.source.type_def, TypeDef::Compact(_) | TypeDef::BitSequence(_)) {
        return Ok(true);
    }
    if builtins::is_raw_byte_sequence(model, id).map_err(|_err| EmitError::Malformed)?
        || builtins::is_string_type(model, id).map_err(|_err| EmitError::Malformed)?
    {
        return Ok(true);
    }
    let canonical = model.canonical_id(id);
    if builtins::match_builtin(model, canonical).is_some() {
        return Ok(true);
    }
    if mode != ClosureMode::Skip
        && builtins::is_fieldless_variant(model, canonical).map_err(|_err| EmitError::Malformed)?
    {
        return Ok(true);
    }
    if mode == ClosureMode::DecodeView {
        if ty.recursive || matches!(ty.source.type_def, TypeDef::Sequence(_)) {
            return Ok(true);
        }
        if let TypeDef::Array { len: _, ty: elem } = ty.source.type_def
            && model.type_by_id(elem).is_some_and(|elem_ty| elem_ty.fixed_size.is_none())
        {
            return Ok(true);
        }
    }
    Ok(false)
}
