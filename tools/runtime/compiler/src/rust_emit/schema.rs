//! Direct-from-[`Model`] scale-info type classification for native Rust code generation.

use bittensor_metadata::depth::Depth;
use bittensor_metadata::registry::{Primitive, TypeDef, TypeId};

use crate::model::{Model, PathOwnership};
use crate::names::{self, Case};
use crate::rust_emit::{self, EmitError};

/// Maximum element count for decoding non-byte fixed arrays inline as `[T; N]`.
pub(crate) const MAX_INLINE_ARRAY_LEN: u32 = 32;

/// Maximum arity of native Rust tuples with standard core trait implementations.
pub(crate) const MAX_NATIVE_TUPLE_LEN: u32 = 12;

/// Number of variants defined by Substrate's `sp_runtime::generic::era::Era`.
const ERA_VARIANTS: usize = 256;

/// Whether a generated Rust type serves an encoder input or a decoded output view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum Role {
    /// Caller-constructed input value passed to an encoder.
    Input,
    /// Zero-copy value or view returned by a decoder.
    View,
}

/// Core/builtin scale-info types mapped directly to handwritten or re-exported Rust types.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum Builtin {
    /// `sp_core::crypto::AccountId32` -> `crate::types::AccountId32([u8; 32])`.
    AccountId32,
    /// `primitive_types::H160` -> `crate::types::H160([u8; 20])`.
    H160,
    /// `primitive_types::H256` -> `crate::types::H256([u8; 32])`.
    H256,
    /// `primitive_types::U256` -> `crate::types::U256([u8; 32])`.
    U256,
    /// `subtensor_runtime_common::NetUid` -> `bittensor_subtensor::weights::NetUid`.
    NetUid,
    /// `subtensor_runtime_common::NetUidStorageIndex` ->
    /// `bittensor_subtensor::weights::NetUidStorageIndex`.
    NetUidStorageIndex,
    /// `sp_runtime::generic::era::Era` -> `bittensor_runtime::era::Era`.
    Era,
}

impl Builtin {
    /// Returns the public type identifier exported from `crate::types`.
    pub(crate) const fn rust_name(self) -> &'static str {
        match self {
            Self::AccountId32 => "AccountId32",
            Self::H160 => "H160",
            Self::H256 => "H256",
            Self::U256 => "U256",
            Self::NetUid => "NetUid",
            Self::NetUidStorageIndex => "NetUidStorageIndex",
            Self::Era => "Era",
        }
    }

    /// Returns whether this builtin implements `Default`.
    pub(crate) const fn implements_default(self) -> bool {
        matches!(self, Self::AccountId32 | Self::H160 | Self::H256 | Self::U256)
    }
}

/// Decomposed standard `Option<T>` variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct OptionParts {
    /// Wire discriminant of `None`.
    pub none_index: u8,
    /// Wire discriminant of `Some`.
    pub some_index: u8,
    /// Payload type of `Some`.
    pub some_ty: TypeId,
}

/// Decomposed standard `Result<T, E>` variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ResultParts {
    /// Wire discriminant of `Ok`.
    pub ok_index: u8,
    /// Wire discriminant of `Err`.
    pub err_index: u8,
    /// Payload type of `Ok`.
    pub ok_ty: TypeId,
    /// Payload type of `Err`.
    pub err_ty: TypeId,
}

/// Result of unwrapping single-field transaction extension explicit wrapper structs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct UnwrappedExtension<'metadata> {
    /// Underlying scale-info type id after unwrapping outer extension wrappers.
    pub ty: TypeId,
    /// Inner named field if an unwrapped wrapper carried a named field.
    pub field_name: Option<&'metadata [u8]>,
    /// Number of scale-info type edges crossed while unwrapping.
    pub edges: u8,
}

/// One structural hop from a `Compact<T>` unwrapped Rust value down to its unsigned integer leaf.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum CompactStep {
    /// Single-field unnamed tuple struct (`Type(inner)` / `.0`).
    TupleStruct {
        /// Module-qualified Rust type path (e.g. `crate::types::TaoBalance`).
        type_path: String,
    },
    /// Single-field named struct (`Type { field: inner }` / `.field`).
    NamedStruct {
        /// Module-qualified Rust type path.
        type_path: String,
        /// Escaped Rust field identifier.
        field: String,
    },
    /// Single-element Rust tuple (`(inner,)` / `.0`).
    UnitTuple,
    /// `bittensor_subtensor::weights::NetUid` (`NetUid::new(raw)` / `.get()`).
    NetUid,
    /// `bittensor_subtensor::weights::NetUidStorageIndex` (`NetUidStorageIndex::new(raw)` / `.get()`).
    NetUidStorageIndex,
}

/// Decomposed target integer of a `Compact<T>` type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CompactTarget {
    /// Scale-info edge count from the `Compact` node down to the unsigned integer leaf.
    pub edges: u8,
    /// Structural wrapper steps from the unwrapped `Compact` Rust type down to the leaf integer.
    pub steps: Vec<CompactStep>,
    /// Underlying unsigned primitive, or `None` for zero-sized `Compact<()>`.
    pub primitive: Option<Primitive>,
}

const _: () = assert!(size_of::<CompactStep>() <= 56, "one compact wrapper step");

/// Matches a scale-info type against a direct builtin Rust type by path and structure.
pub(crate) fn match_builtin(model: &Model<'_>, id: TypeId) -> Option<Builtin> {
    let ty = model.type_by_id(id)?;
    let path = ty.path.as_slice();
    if path == [b"sp_core".as_slice(), b"crypto", b"AccountId32"]
        && composite_single_array(model, id, 32, Primitive::U8)
    {
        return Some(Builtin::AccountId32);
    }
    if path == [b"primitive_types".as_slice(), b"H160"]
        && composite_single_array(model, id, 20, Primitive::U8)
    {
        return Some(Builtin::H160);
    }
    if path == [b"primitive_types".as_slice(), b"H256"]
        && composite_single_array(model, id, 32, Primitive::U8)
    {
        return Some(Builtin::H256);
    }
    if path == [b"primitive_types".as_slice(), b"U256"]
        && (composite_single_array(model, id, 4, Primitive::U64)
            || composite_single_array(model, id, 32, Primitive::U8))
    {
        return Some(Builtin::U256);
    }
    if path == [b"subtensor_runtime_common".as_slice(), b"NetUid"]
        && composite_single_primitive(model, id, Primitive::U16)
    {
        return Some(Builtin::NetUid);
    }
    if path == [b"subtensor_runtime_common".as_slice(), b"NetUidStorageIndex"]
        && composite_single_primitive(model, id, Primitive::U16)
    {
        return Some(Builtin::NetUidStorageIndex);
    }
    if path == [b"sp_runtime".as_slice(), b"generic", b"era", b"Era"] && is_era_variant(model, id) {
        return Some(Builtin::Era);
    }
    None
}

/// Returns whether `id` is a 1-field composite wrapping `[expected_primitive; expected_len]`.
fn composite_single_array(
    model: &Model<'_>,
    id: TypeId,
    expected_len: u32,
    expected_primitive: Primitive,
) -> bool {
    let Some(inner) = single_composite_field(model, id) else { return false };
    let Some(inner_ty) = model.type_by_id(inner) else { return false };
    let TypeDef::Array { len, ty: elem } = inner_ty.source.type_def else { return false };
    if len != expected_len {
        return false;
    }
    matches!(
        model.type_by_id(elem).map(|entry| entry.source.type_def),
        Some(TypeDef::Primitive(primitive)) if primitive == expected_primitive
    )
}

/// Returns whether `id` is a 1-field composite wrapping `expected_primitive`.
fn composite_single_primitive(
    model: &Model<'_>,
    id: TypeId,
    expected_primitive: Primitive,
) -> bool {
    let Some(inner) = single_composite_field(model, id) else { return false };
    matches!(
        model.type_by_id(inner).map(|entry| entry.source.type_def),
        Some(TypeDef::Primitive(primitive)) if primitive == expected_primitive
    )
}

/// Returns whether `id` has Substrate's `Era` variant structure (Immortal=0, Mortal 1..=255 u8).
fn is_era_variant(model: &Model<'_>, id: TypeId) -> bool {
    let Some(ty) = model.type_by_id(id) else { return false };
    let TypeDef::Variant(variants) = ty.source.type_def else { return false };
    if crate::cast::widen_u32_to_usize(variants.len()) != ERA_VARIANTS {
        return false;
    }
    let mut seen = [false; ERA_VARIANTS];
    for variant in &variants {
        let Ok(variant) = variant else { return false };
        let Some(slot) = seen.get_mut(usize::from(variant.index)) else { return false };
        if *slot {
            return false;
        }
        *slot = true;
        if variant.index == 0 {
            if variant.name != b"Immortal" || !variant.fields.is_empty() {
                return false;
            }
            continue;
        }
        let mut fields = variant.fields.iter();
        let (Some(Ok(field)), None) = (fields.next(), fields.next()) else { return false };
        if !matches!(
            model.type_by_id(field.ty).map(|entry| entry.source.type_def),
            Some(TypeDef::Primitive(Primitive::U8))
        ) {
            return false;
        }
    }
    seen.iter().all(|&present| present)
}

/// Returns the sole field type of a 1-field composite, if `id` is one.
pub(crate) fn single_composite_field(model: &Model<'_>, id: TypeId) -> Option<TypeId> {
    let ty = model.type_by_id(id)?;
    let TypeDef::Composite(fields) = ty.source.type_def else { return None };
    let mut iter = fields.iter();
    let (Some(Ok(field)), None) = (iter.next(), iter.next()) else { return None };
    Some(field.ty)
}

/// Returns the inner sequence or string type of a transparent container wrapper (excluding
/// `Compact`).
pub(crate) fn transparent_container_inner(model: &Model<'_>, id: TypeId) -> Option<TypeId> {
    let ty = model.type_by_id(id)?;
    let TypeDef::Composite(fields) = ty.source.type_def else { return None };
    let mut iter = fields.iter();
    let (Some(Ok(field)), None) = (iter.next(), iter.next()) else { return None };
    if field.name.is_some() {
        return None;
    }
    let path = ty.path.as_slice();
    let bounded_vec = path == [b"bounded_collections".as_slice(), b"bounded_vec", b"BoundedVec"]
        || path == [b"bounded_collections".as_slice(), b"weak_bounded_vec", b"WeakBoundedVec"];
    if bounded_vec {
        let inner_ty = model.type_by_id(field.ty)?;
        return if matches!(inner_ty.source.type_def, TypeDef::Sequence(_)) {
            Some(field.ty)
        } else {
            None
        };
    }
    if path == [b"bounded_collections".as_slice(), b"bounded_btree_map", b"BoundedBTreeMap"] {
        return Some(field.ty);
    }
    if matches!(ty.path_ownership, PathOwnership::Anonymous) {
        let is_std_container = path == [b"BTreeSet".as_slice()]
            || path == [b"BTreeMap".as_slice()]
            || path == [b"Cow".as_slice()];
        if is_std_container {
            let inner_ty = model.type_by_id(field.ty)?;
            if matches!(
                inner_ty.source.type_def,
                TypeDef::Sequence(_) | TypeDef::Primitive(Primitive::Str)
            ) {
                return Some(field.ty);
            }
        }
    }
    None
}

/// Returns the transparent inner type of `id` if it is `Compact<T>` or a transparent container.
pub(crate) fn transparent_inner(model: &Model<'_>, id: TypeId) -> Option<TypeId> {
    let ty = model.type_by_id(id)?;
    if let TypeDef::Compact(inner) = ty.source.type_def {
        return Some(inner);
    }
    transparent_container_inner(model, id)
}

/// Unwraps transparent container wrappers without unwrapping `Compact<T>`.
pub(crate) fn unwrap_container(model: &Model<'_>, id: TypeId) -> Result<(TypeId, u8), EmitError> {
    let mut current = id;
    let mut depth = Depth::ROOT;
    let mut edges: u8 = 0;
    // Bound: `depth.descend()` succeeds at most `MAX_TYPE_NESTING` times.
    while let Some(next) = transparent_container_inner(model, current) {
        depth = depth.descend().map_err(|_err| EmitError::Malformed)?;
        edges = edges.saturating_add(1);
        current = next;
    }
    Ok((current, edges))
}

/// Unwraps `Compact<T>` and transparent container wrappers iteratively.
pub(crate) fn unwrap_transparent(model: &Model<'_>, id: TypeId) -> Result<(TypeId, u8), EmitError> {
    let mut current = id;
    let mut depth = Depth::ROOT;
    let mut edges: u8 = 0;
    // Bound: `depth.descend()` succeeds at most `MAX_TYPE_NESTING` times.
    while let Some(next) = transparent_inner(model, current) {
        depth = depth.descend().map_err(|_err| EmitError::Malformed)?;
        edges = edges.saturating_add(1);
        current = next;
    }
    Ok((current, edges))
}

/// Returns whether `id` (after unwrapping transparent containers) is a raw `Vec<u8>` byte sequence.
pub(crate) fn is_raw_byte_sequence(model: &Model<'_>, id: TypeId) -> Result<bool, EmitError> {
    let (unwrapped, _) = unwrap_container(model, id)?;
    let ty = model.type_by_id(unwrapped).ok_or(EmitError::Malformed)?;
    let TypeDef::Sequence(elem) = ty.source.type_def else { return Ok(false) };
    let elem_ty = model.type_by_id(elem).ok_or(EmitError::Malformed)?;
    Ok(!elem_ty.has_path() && elem_ty.source.type_def == TypeDef::Primitive(Primitive::U8))
}

/// Returns whether `id` (after unwrapping transparent containers) is a UTF-8 `str` primitive.
pub(crate) fn is_string_type(model: &Model<'_>, id: TypeId) -> Result<bool, EmitError> {
    let (unwrapped, _) = unwrap_container(model, id)?;
    let ty = model.type_by_id(unwrapped).ok_or(EmitError::Malformed)?;
    Ok(!ty.has_path() && ty.source.type_def == TypeDef::Primitive(Primitive::Str))
}

/// Returns whether `[elem; len]` is a raw byte array `[u8; N]`.
pub(crate) fn is_byte_array(model: &Model<'_>, elem: TypeId) -> Result<bool, EmitError> {
    let elem_ty = model.type_by_id(elem).ok_or(EmitError::Malformed)?;
    Ok(!elem_ty.has_path() && elem_ty.source.type_def == TypeDef::Primitive(Primitive::U8))
}

/// Returns whether a non-byte fixed array `[elem; len]` decodes via `Cursor<'a, Elem>` on view.
pub(crate) fn is_array_cursor(
    model: &Model<'_>,
    len: u32,
    elem: TypeId,
) -> Result<bool, EmitError> {
    if len == 0 || is_byte_array(model, elem)? {
        return Ok(false);
    }
    let elem_ty = model.type_by_id(elem).ok_or(EmitError::Malformed)?;
    Ok(elem_ty.fixed_size.is_none() || len > MAX_INLINE_ARRAY_LEN)
}

/// Matches a standard `Option<T>` enum (`path == ["Option"]`, `None` unit + `Some(T)`).
pub(crate) fn match_option(model: &Model<'_>, id: TypeId) -> Option<OptionParts> {
    let ty = model.type_by_id(id)?;
    if ty.path.as_slice() != [b"Option".as_slice()] {
        return None;
    }
    let TypeDef::Variant(variants) = ty.source.type_def else { return None };
    if variants.len() != 2 {
        return None;
    }
    let mut none_index = None;
    let mut some = None;
    for variant in &variants {
        let Ok(variant) = variant else { return None };
        if variant.name == b"None" && variant.fields.is_empty() {
            none_index = Some(variant.index);
        } else if variant.name == b"Some" {
            let mut fields = variant.fields.iter();
            let (Some(Ok(field)), None) = (fields.next(), fields.next()) else { return None };
            some = Some((variant.index, field.ty));
        } else {
            return None;
        }
    }
    let (Some(none_index), Some((some_index, some_ty))) = (none_index, some) else {
        return None;
    };
    Some(OptionParts { none_index, some_index, some_ty })
}

/// Matches a standard `Result<T, E>` enum (`path == ["Result"]`, `Ok(T)` + `Err(E)`).
pub(crate) fn match_result(model: &Model<'_>, id: TypeId) -> Option<ResultParts> {
    let ty = model.type_by_id(id)?;
    if ty.path.as_slice() != [b"Result".as_slice()] {
        return None;
    }
    let TypeDef::Variant(variants) = ty.source.type_def else { return None };
    if variants.len() != 2 {
        return None;
    }
    let mut ok = None;
    let mut error_branch = None;
    for variant in &variants {
        let Ok(variant) = variant else { return None };
        let mut fields = variant.fields.iter();
        let (Some(Ok(field)), None) = (fields.next(), fields.next()) else { return None };
        if variant.name == b"Ok" {
            ok = Some((variant.index, field.ty));
        } else if variant.name == b"Err" {
            error_branch = Some((variant.index, field.ty));
        } else {
            return None;
        }
    }
    let (Some((ok_index, ok_ty)), Some((err_index, err_ty))) = (ok, error_branch) else {
        return None;
    };
    Some(ResultParts { ok_index, err_index, ok_ty, err_ty })
}

/// Returns whether `id` is a non-empty fieldless variant enum (excluding `Era`, `Option`,
/// `Result`).
pub(crate) fn is_fieldless_variant(model: &Model<'_>, id: TypeId) -> Result<bool, EmitError> {
    if match_builtin(model, id).is_some()
        || match_option(model, id).is_some()
        || match_result(model, id).is_some()
    {
        return Ok(false);
    }
    let ty = model.type_by_id(id).ok_or(EmitError::Malformed)?;
    let TypeDef::Variant(variants) = ty.source.type_def else { return Ok(false) };
    if variants.is_empty() {
        return Ok(false);
    }
    for variant in &variants {
        let variant = variant.map_err(|_err| EmitError::Malformed)?;
        for field in &variant.fields {
            let field = field.map_err(|_err| EmitError::Malformed)?;
            if model.type_carries_data(field.ty).map_err(|_err| EmitError::Malformed)? {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

/// Unwraps single-field transaction extension wrapper structs while stopping at builtins and
/// domain newtypes wrapping bare primitives or arrays.
pub(crate) fn unwrap_extension_explicit<'metadata>(
    model: &Model<'metadata>,
    id: TypeId,
) -> Result<UnwrappedExtension<'metadata>, EmitError> {
    let mut current = id;
    let mut field_name = None;
    let mut edges: u8 = 0;
    let mut depth = Depth::ROOT;
    // Bound: `depth.descend()` succeeds at most `MAX_TYPE_NESTING` times.
    loop {
        if match_builtin(model, current).is_some() {
            break;
        }
        let ty = model.type_by_id(current).ok_or(EmitError::Malformed)?;
        let TypeDef::Composite(fields) = ty.source.type_def else { break };
        let Some(sole) = single_data_carrying_field(model, &fields)? else { break };
        let is_outer = edges == 0;
        let inner = model.type_by_id(sole.ty).ok_or(EmitError::Malformed)?;
        let wraps_raw_leaf = matches!(
            inner.source.type_def,
            TypeDef::Primitive(_) | TypeDef::Array { len: _, ty: _ }
        );
        if !is_outer && wraps_raw_leaf {
            break;
        }
        depth = depth.descend().map_err(|_err| EmitError::Malformed)?;
        edges = edges.saturating_add(1);
        if let Some(name) = sole.name {
            field_name = Some(name);
        }
        current = sole.ty;
    }
    Ok(UnwrappedExtension { ty: current, field_name, edges })
}

/// Sole data-carrying field of a composite.
struct SoleField<'metadata> {
    /// Upstream field name, when named.
    name: Option<&'metadata [u8]>,
    /// Field type id.
    ty: TypeId,
}

/// Returns the sole data-carrying field of `fields`, or `None` when zero or multiple exist.
fn single_data_carrying_field<'metadata>(
    model: &Model<'metadata>,
    fields: &bittensor_metadata::registry::field::Fields<'metadata>,
) -> Result<Option<SoleField<'metadata>>, EmitError> {
    let mut found = None;
    for field in fields {
        let field = field.map_err(|_err| EmitError::Malformed)?;
        if !model.type_carries_data(field.ty).map_err(|_err| EmitError::Malformed)? {
            continue;
        }
        if found.is_some() {
            return Ok(None);
        }
        found = Some(SoleField { name: field.name, ty: field.ty });
    }
    Ok(found)
}

/// Walks from a `Compact(inner)` type through any single-field newtypes down to its unsigned
/// integer leaf, recording scale-info depth edges and Rust field-access / construction steps.
pub(crate) fn trace_compact_leaf<F: FnMut(TypeId) -> Result<String, EmitError>>(
    model: &Model<'_>,
    inner: TypeId,
    mut type_path_of: F,
) -> Result<CompactTarget, EmitError> {
    let mut current = inner;
    let mut edges: u8 = 1;
    let mut steps = Vec::new();
    let mut depth = Depth::ROOT;
    // Bound: `depth.descend()` succeeds at most `MAX_TYPE_NESTING` times.
    loop {
        let canonical = model.canonical_id(current);
        let ty = model.type_by_id(canonical).ok_or(EmitError::Malformed)?;
        if ty.fixed_size == Some(0) {
            return Ok(CompactTarget { edges, steps, primitive: None });
        }
        if let Some(builtin) = match_builtin(model, canonical) {
            return compact_builtin_target(builtin, edges, steps);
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
                return Ok(CompactTarget { edges, steps, primitive: Some(primitive) });
            }
            TypeDef::Composite(fields) => {
                let sole =
                    single_data_carrying_field(model, &fields)?.ok_or(EmitError::Malformed)?;
                let type_path = type_path_of(canonical)?;
                let step = match sole.name {
                    Some(bytes) => {
                        let raw = names::identifier(bytes, Case::Snake)
                            .map_err(|_err| EmitError::Malformed)?;
                        CompactStep::NamedStruct { type_path, field: rust_emit::rust_ident(&raw) }
                    }
                    None => CompactStep::TupleStruct { type_path },
                };
                steps.push(step);
                depth = depth.descend().map_err(|_err| EmitError::Malformed)?;
                edges = edges.saturating_add(1);
                current = sole.ty;
            }
            TypeDef::Tuple(items) => {
                let next_ty = sole_tuple_item(model, &items)?;
                steps.push(CompactStep::UnitTuple);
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

/// Completes a compact leaf walk for `NetUid` or `NetUidStorageIndex`.
fn compact_builtin_target(
    builtin: Builtin,
    edges: u8,
    mut steps: Vec<CompactStep>,
) -> Result<CompactTarget, EmitError> {
    let step = match builtin {
        Builtin::NetUid => CompactStep::NetUid,
        Builtin::NetUidStorageIndex => CompactStep::NetUidStorageIndex,
        Builtin::AccountId32 | Builtin::H160 | Builtin::H256 | Builtin::U256 | Builtin::Era => {
            return Err(EmitError::Malformed);
        }
    };
    steps.push(step);
    Ok(CompactTarget { edges: edges.saturating_add(1), steps, primitive: Some(Primitive::U16) })
}

/// Returns the sole data-carrying item type of a tuple.
fn sole_tuple_item(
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

/// Returns the native Rust primitive type string for `primitive`.
pub(crate) const fn primitive_rust_type(primitive: Primitive, lifetime: &str) -> &'static str {
    let _ = lifetime;
    match primitive {
        Primitive::Bool => "bool",
        Primitive::Char => "char",
        Primitive::Str => "&str",
        Primitive::U8 => "u8",
        Primitive::U16 => "u16",
        Primitive::U32 => "u32",
        Primitive::U64 => "u64",
        Primitive::U128 => "u128",
        Primitive::I8 => "i8",
        Primitive::I16 => "i16",
        Primitive::I32 => "i32",
        Primitive::I64 => "i64",
        Primitive::I128 => "i128",
        Primitive::U256 | Primitive::I256 => "[u8; 32]",
    }
}

/// Returns the short `PascalCase` name of `primitive` for generic monomorphization.
pub(crate) const fn primitive_short_pascal(primitive: Primitive) -> &'static str {
    match primitive {
        Primitive::Bool => "Bool",
        Primitive::Char => "Char",
        Primitive::Str => "Str",
        Primitive::U8 => "U8",
        Primitive::U16 => "U16",
        Primitive::U32 => "U32",
        Primitive::U64 => "U64",
        Primitive::U128 => "U128",
        Primitive::U256 => "U256",
        Primitive::I8 => "I8",
        Primitive::I16 => "I16",
        Primitive::I32 => "I32",
        Primitive::I64 => "I64",
        Primitive::I128 => "I128",
        Primitive::I256 => "I256",
    }
}
