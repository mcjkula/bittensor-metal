//! Checks that a type has the shape a caller depends on: its path, a newtype of one unnamed
//! field, a primitive, a byte array or `H256`.

use core::error::Error;
use core::fmt;

use crate::decode::QueryError;
use crate::registry::path::Path;
use crate::registry::wire::ViewError;
use crate::registry::{Primitive, TypeDef, TypeId};
use crate::value::Resolver;

/// The first path segment of `H256`.
pub const PRIMITIVE_TYPES: &[u8] = b"primitive_types";

/// The last path segment of `H256`.
pub const H256: &[u8] = b"H256";

/// Bytes of an `H256`.
const H256_BYTES: u32 = 32;

/// Reasons a type does not have the expected shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SchemaError {
    /// The metadata is malformed.
    Malformed,
    /// The type does not have the expected shape.
    MetadataMismatch,
    /// A type id names no type of the registry.
    UnknownType,
}

impl fmt::Display for SchemaError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::Malformed => "metadata is malformed",
            Self::MetadataMismatch => "type does not have the expected shape",
            Self::UnknownType => "type id names no registered type",
        })
    }
}

impl Error for SchemaError {}

// laws: unverified -- iterates slice elements via core::slice::Iter
/// Returns whether `path` is exactly the segments `expected`.
pub fn path_equals(path: &Path<'_>, expected: &[&[u8]]) -> Result<bool, SchemaError> {
    let mut segments = path.iter();
    for &wanted in expected {
        match segments.next() {
            None => return Ok(false),
            Some(Err(_)) => return Err(SchemaError::Malformed),
            Some(Ok(segment)) if segment != wanted => return Ok(false),
            Some(Ok(_)) => {}
        }
    }
    match segments.next() {
        None => Ok(true),
        Some(Ok(_)) => Ok(false),
        Some(Err(_)) => Err(SchemaError::Malformed),
    }
}

// laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
/// Requires the path of `type_id` to be `expected`.
pub fn require_path<'bytes, R: Resolver<'bytes> + ?Sized>(
    resolver: &R,
    type_id: TypeId,
    expected: &[&[u8]],
) -> Result<(), SchemaError> {
    if let Some(dynamic) = resolver.as_dyn() {
        return require_path_dyn(dynamic, type_id, expected);
    }
    require_path_inner(resolver, type_id, expected)
}

/// Shared non-generic path check over any [`Resolver`].
// reason: collapses 3 per-resolver `require_path` copies into 1 symbol on Cortex-M33.
#[inline(never)]
fn require_path_dyn(
    resolver: &dyn Resolver<'_>,
    type_id: TypeId,
    expected: &[&[u8]],
) -> Result<(), SchemaError> {
    require_path_inner(resolver, type_id, expected)
}

/// Checks that `type_id` has path `expected`.
fn require_path_inner<'bytes, R: Resolver<'bytes> + ?Sized>(
    resolver: &R,
    type_id: TypeId,
    expected: &[&[u8]],
) -> Result<(), SchemaError> {
    if !path_equals(&resolver.type_path(type_id).map_err(looked_up)?, expected)? {
        return Err(SchemaError::MetadataMismatch);
    }
    Ok(())
}

// laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
/// Requires `type_id` to be the unit tuple with an empty path.
pub fn require_void<'bytes, R: Resolver<'bytes> + ?Sized>(
    resolver: &R,
    type_id: TypeId,
) -> Result<(), SchemaError> {
    if let Some(dynamic) = resolver.as_dyn() {
        return require_void_dyn(dynamic, type_id);
    }
    require_void_inner(resolver, type_id)
}

/// Shared non-generic unit check over any [`Resolver`].
// reason: collapses 3 per-resolver `require_void` copies into 1 symbol on Cortex-M33.
#[inline(never)]
fn require_void_dyn(resolver: &dyn Resolver<'_>, type_id: TypeId) -> Result<(), SchemaError> {
    require_void_inner(resolver, type_id)
}

/// Checks that `type_id` is the unit tuple with an empty path.
fn require_void_inner<'bytes, R: Resolver<'bytes> + ?Sized>(
    resolver: &R,
    type_id: TypeId,
) -> Result<(), SchemaError> {
    let portable = resolver.portable_type(type_id).map_err(looked_up)?;
    if !path_equals(&portable.path, &[])? {
        return Err(SchemaError::MetadataMismatch);
    }
    match portable.type_def {
        TypeDef::Tuple(items) if items.is_empty() => Ok(()),
        TypeDef::Tuple(_)
        | TypeDef::Composite(_)
        | TypeDef::Variant(_)
        | TypeDef::Sequence(_)
        | TypeDef::Array { len: _, ty: _ }
        | TypeDef::Primitive(_)
        | TypeDef::Compact(_)
        | TypeDef::BitSequence(_) => Err(SchemaError::MetadataMismatch),
    }
}

// laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
/// Requires `type_id` to be a composite of one unnamed field, and returns the field's type.
pub fn require_single_unnamed_field<'bytes, R: Resolver<'bytes> + ?Sized>(
    resolver: &R,
    type_id: TypeId,
) -> Result<TypeId, SchemaError> {
    if let Some(dynamic) = resolver.as_dyn() {
        return require_single_unnamed_field_dyn(dynamic, type_id);
    }
    require_single_unnamed_field_inner(resolver, type_id)
}

/// Shared non-generic newtype check over any [`Resolver`].
// reason: collapses 3 per-resolver `require_single_unnamed_field` copies into 1 symbol on Cortex-M33.
#[inline(never)]
fn require_single_unnamed_field_dyn(
    resolver: &dyn Resolver<'_>,
    type_id: TypeId,
) -> Result<TypeId, SchemaError> {
    require_single_unnamed_field_inner(resolver, type_id)
}

/// Checks that `type_id` is a composite of one unnamed field.
fn require_single_unnamed_field_inner<'bytes, R: Resolver<'bytes> + ?Sized>(
    resolver: &R,
    type_id: TypeId,
) -> Result<TypeId, SchemaError> {
    let TypeDef::Composite(fields) = resolver.type_def(type_id).map_err(looked_up)? else {
        return Err(SchemaError::MetadataMismatch);
    };
    if fields.len() != 1 {
        return Err(SchemaError::MetadataMismatch);
    }
    let mut iter = fields.iter();
    let Some(field) = iter.next() else { return Err(SchemaError::MetadataMismatch) };
    let field = field.map_err(viewed)?;
    if iter.next().is_some() || field.name.is_some() {
        return Err(SchemaError::MetadataMismatch);
    }
    Ok(field.ty)
}

// laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
/// Requires `type_id` to be the primitive `expected`.
pub fn require_primitive<'bytes, R: Resolver<'bytes> + ?Sized>(
    resolver: &R,
    type_id: TypeId,
    expected: Primitive,
) -> Result<(), SchemaError> {
    if let Some(dynamic) = resolver.as_dyn() {
        return require_primitive_dyn(dynamic, type_id, expected);
    }
    require_primitive_inner(resolver, type_id, expected)
}

/// Shared non-generic primitive check over any [`Resolver`].
// reason: collapses 3 per-resolver `require_primitive` copies into 1 symbol on Cortex-M33.
#[inline(never)]
fn require_primitive_dyn(
    resolver: &dyn Resolver<'_>,
    type_id: TypeId,
    expected: Primitive,
) -> Result<(), SchemaError> {
    require_primitive_inner(resolver, type_id, expected)
}

/// Checks that `type_id` is `expected`.
fn require_primitive_inner<'bytes, R: Resolver<'bytes> + ?Sized>(
    resolver: &R,
    type_id: TypeId,
    expected: Primitive,
) -> Result<(), SchemaError> {
    if resolver.type_def(type_id).map_err(looked_up)? != TypeDef::Primitive(expected) {
        return Err(SchemaError::MetadataMismatch);
    }
    Ok(())
}

// laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
/// Requires `type_id` to be an array of `expected_len` `u8`.
pub fn require_byte_array<'bytes, R: Resolver<'bytes> + ?Sized>(
    resolver: &R,
    type_id: TypeId,
    expected_len: u32,
) -> Result<(), SchemaError> {
    if let Some(dynamic) = resolver.as_dyn() {
        return require_byte_array_dyn(dynamic, type_id, expected_len);
    }
    require_byte_array_inner(resolver, type_id, expected_len)
}

/// Shared non-generic byte-array check over any [`Resolver`].
// reason: collapses 3 per-resolver `require_byte_array` copies into 1 symbol on Cortex-M33.
#[inline(never)]
fn require_byte_array_dyn(
    resolver: &dyn Resolver<'_>,
    type_id: TypeId,
    expected_len: u32,
) -> Result<(), SchemaError> {
    require_byte_array_inner(resolver, type_id, expected_len)
}

/// Checks that `type_id` is `[u8; expected_len]`.
fn require_byte_array_inner<'bytes, R: Resolver<'bytes> + ?Sized>(
    resolver: &R,
    type_id: TypeId,
    expected_len: u32,
) -> Result<(), SchemaError> {
    let TypeDef::Array { len, ty } = resolver.type_def(type_id).map_err(looked_up)? else {
        return Err(SchemaError::MetadataMismatch);
    };
    if len != expected_len {
        return Err(SchemaError::MetadataMismatch);
    }
    require_primitive_inner(resolver, ty, Primitive::U8)
}

// laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
/// Requires `type_id` to be `primitive_types::H256`, a newtype of 32 bytes.
pub fn require_h256<'bytes, R: Resolver<'bytes> + ?Sized>(
    resolver: &R,
    type_id: TypeId,
) -> Result<(), SchemaError> {
    if let Some(dynamic) = resolver.as_dyn() {
        return require_h256_dyn(dynamic, type_id);
    }
    require_h256_inner(resolver, type_id)
}

/// Shared non-generic `H256` check over any [`Resolver`].
// reason: collapses 3 per-resolver `require_h256` copies into 1 symbol on Cortex-M33.
#[inline(never)]
fn require_h256_dyn(resolver: &dyn Resolver<'_>, type_id: TypeId) -> Result<(), SchemaError> {
    require_h256_inner(resolver, type_id)
}

/// Checks that `type_id` is `primitive_types::H256`.
fn require_h256_inner<'bytes, R: Resolver<'bytes> + ?Sized>(
    resolver: &R,
    type_id: TypeId,
) -> Result<(), SchemaError> {
    require_path_inner(resolver, type_id, &[PRIMITIVE_TYPES, H256])?;
    let inner = require_single_unnamed_field_inner(resolver, type_id)?;
    require_byte_array_inner(resolver, inner, H256_BYTES)
}

/// Maps a failed lookup to a failed check.
const fn looked_up(failure: QueryError) -> SchemaError {
    match failure {
        QueryError::Malformed => SchemaError::Malformed,
        QueryError::UnknownType => SchemaError::UnknownType,
    }
}

/// Maps an unreadable field to malformed metadata.
const fn viewed(_: ViewError) -> SchemaError {
    SchemaError::Malformed
}
