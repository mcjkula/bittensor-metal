//! Type queries that follow the registry: the primitive a newtype wraps, the format of a bit
//! sequence and the types of a storage key's parts.

use core::error::Error;
use core::fmt;

use crate::decode::QueryError;
use crate::depth::Depth;
use crate::registry::bits::{BitOrder, BitSequenceDef, BitSequenceFormat, BitStore};
use crate::registry::field::{Field, Fields};
use crate::registry::sequence::CountedIter;
use crate::registry::wire::ViewError;
use crate::registry::{Primitive, TypeDef, TypeId, TypeIds};
use crate::value::Resolver;

/// The last path segment of the bit order that numbers bits from the least significant.
const LSB0: &[u8] = b"Lsb0";

/// The last path segment of the bit order that numbers bits from the most significant.
const MSB0: &[u8] = b"Msb0";

/// Reasons the primitive a type wraps cannot be resolved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrimitiveError {
    /// The type wraps no single primitive.
    InvalidPrimitive,
    /// The metadata or its workspace holds bytes the lookup cannot read.
    Malformed,
    /// The wrapping nests deeper than the budget.
    NestingTooDeep,
    /// A type id names no type of the registry.
    UnknownType,
}

impl fmt::Display for PrimitiveError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidPrimitive => "type wraps no single primitive",
            Self::Malformed => "metadata or workspace is malformed",
            Self::NestingTooDeep => "type nesting exceeds the limit",
            Self::UnknownType => "type id names no registered type",
        })
    }
}

impl Error for PrimitiveError {}

/// The primitive a type wraps, or `None` for a unit, and the budget left below it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ResolvedPrimitive {
    /// The wrapped primitive, or `None` when the type is an empty composite or tuple.
    pub primitive: Option<Primitive>,
    /// The budget at the primitive.
    pub depth: Depth,
}

// laws: unverified -- derived Debug and PartialEq format or compare borrowed slices
/// The types of a storage key's parts: the key type itself when there is one part, otherwise
/// the items of its tuple or the fields of its composite.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyTypes<'bytes> {
    /// One part of the key type.
    Single(TypeId),
    /// The fields of a composite key type.
    Fields(Fields<'bytes>),
    /// The items of a tuple key type.
    Items(TypeIds<'bytes>),
}

impl<'bytes> KeyTypes<'bytes> {
    /// Returns the part types in order.
    #[must_use]
    pub const fn iter(&self) -> KeyTypeIter<'bytes> {
        match *self {
            Self::Single(ty) => KeyTypeIter::Single(Some(ty)),
            Self::Fields(fields) => KeyTypeIter::Fields(fields.iter()),
            Self::Items(items) => KeyTypeIter::Items(items.iter()),
        }
    }
}

// laws: unverified -- derived Debug formats borrowed slices through a trait object
/// The part types of a storage key, in order.
#[derive(Debug, Clone)]
pub enum KeyTypeIter<'bytes> {
    /// The one part, until it is taken.
    Single(Option<TypeId>),
    /// The fields of a composite key type.
    Fields(CountedIter<'bytes, Field<'bytes>>),
    /// The items of a tuple key type.
    Items(CountedIter<'bytes, TypeId>),
}

impl<'bytes> IntoIterator for &KeyTypes<'bytes> {
    type Item = Result<TypeId, ViewError>;
    type IntoIter = KeyTypeIter<'bytes>;

    fn into_iter(self) -> KeyTypeIter<'bytes> {
        self.iter()
    }
}

impl Iterator for KeyTypeIter<'_> {
    type Item = Result<TypeId, ViewError>;

    // laws: unverified -- splits input byte slice prefix via core::slice::split_first
    fn next(&mut self) -> Option<Result<TypeId, ViewError>> {
        match self {
            Self::Single(ty) => ty.take().map(Ok),
            Self::Fields(fields) => fields.next().map(|field| field.map(|read| read.ty)),
            Self::Items(items) => items.next(),
        }
    }
}

/// Follows `id` through composites and tuples of one child to the primitive it wraps.
pub(crate) fn resolve_primitive<'bytes, R: Resolver<'bytes> + ?Sized>(
    resolver: &R,
    id: TypeId,
    depth: Depth,
) -> Result<ResolvedPrimitive, PrimitiveError> {
    if let Some(dynamic) = resolver.as_dyn() {
        return resolve_primitive_dyn(dynamic, id, depth);
    }
    resolve_primitive_inner(resolver, id, depth)
}

/// Shared non-generic primitive resolution over any [`Resolver`].
// reason: collapses 3 per-resolver `resolve_primitive` copies into 1 symbol on Cortex-M33.
#[inline(never)]
fn resolve_primitive_dyn(
    resolver: &dyn Resolver<'_>,
    id: TypeId,
    depth: Depth,
) -> Result<ResolvedPrimitive, PrimitiveError> {
    resolve_primitive_inner(resolver, id, depth)
}

/// Follows `id` through single-child composites and tuples to the primitive it wraps.
pub(crate) fn resolve_primitive_inner<'bytes, R: Resolver<'bytes> + ?Sized>(
    resolver: &R,
    id: TypeId,
    depth: Depth,
) -> Result<ResolvedPrimitive, PrimitiveError> {
    let mut current = id;
    let mut current_depth = depth;
    // Bound: each pass descends one level, so the depth budget ends the loop.
    loop {
        let child = match resolver.type_def(current).map_err(looked_up)? {
            TypeDef::Primitive(primitive) => {
                return Ok(ResolvedPrimitive { primitive: Some(primitive), depth: current_depth });
            }
            TypeDef::Composite(fields) => match fields.len() {
                0 => return Ok(ResolvedPrimitive { primitive: None, depth: current_depth }),
                1 => match fields.iter().next() {
                    Some(Ok(field)) => field.ty,
                    Some(Err(_)) => return Err(PrimitiveError::Malformed),
                    None => return Err(PrimitiveError::InvalidPrimitive),
                },
                _ => return Err(PrimitiveError::InvalidPrimitive),
            },
            TypeDef::Tuple(items) => match items.len() {
                0 => return Ok(ResolvedPrimitive { primitive: None, depth: current_depth }),
                1 => match items.iter().next() {
                    Some(Ok(item)) => item,
                    Some(Err(_)) => return Err(PrimitiveError::Malformed),
                    None => return Err(PrimitiveError::InvalidPrimitive),
                },
                _ => return Err(PrimitiveError::InvalidPrimitive),
            },
            TypeDef::Variant(_)
            | TypeDef::Sequence(_)
            | TypeDef::Array { len: _, ty: _ }
            | TypeDef::Compact(_)
            | TypeDef::BitSequence(_) => return Err(PrimitiveError::InvalidPrimitive),
        };
        current = child;
        let Ok(below) = current_depth.descend() else {
            return Err(PrimitiveError::NestingTooDeep);
        };
        current_depth = below;
    }
}

// laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
/// Returns the store and order of the bit sequence `definition`.
pub fn bit_sequence_format<'bytes, R: Resolver<'bytes> + ?Sized>(
    resolver: &R,
    definition: BitSequenceDef,
) -> Result<BitSequenceFormat, QueryError> {
    if let Some(dynamic) = resolver.as_dyn() {
        return bit_sequence_format_dyn(dynamic, definition);
    }
    bit_sequence_format_inner(resolver, definition)
}

/// Shared non-generic bit-sequence format lookup over any [`Resolver`].
// reason: collapses 3 per-resolver `bit_sequence_format` copies into 1 symbol on Cortex-M33.
#[inline(never)]
fn bit_sequence_format_dyn(
    resolver: &dyn Resolver<'_>,
    definition: BitSequenceDef,
) -> Result<BitSequenceFormat, QueryError> {
    bit_sequence_format_inner(resolver, definition)
}

/// Resolves the store and order of `definition`.
pub(crate) fn bit_sequence_format_inner<'bytes, R: Resolver<'bytes> + ?Sized>(
    resolver: &R,
    definition: BitSequenceDef,
) -> Result<BitSequenceFormat, QueryError> {
    let store = match resolver.type_def(definition.store_type)? {
        TypeDef::Primitive(Primitive::U8) => BitStore::U8,
        TypeDef::Primitive(Primitive::U16) => BitStore::U16,
        TypeDef::Primitive(Primitive::U32) => BitStore::U32,
        TypeDef::Primitive(Primitive::U64) => BitStore::U64,
        TypeDef::Primitive(_)
        | TypeDef::Composite(_)
        | TypeDef::Variant(_)
        | TypeDef::Sequence(_)
        | TypeDef::Array { len: _, ty: _ }
        | TypeDef::Tuple(_)
        | TypeDef::Compact(_)
        | TypeDef::BitSequence(_) => return Err(QueryError::Malformed),
    };
    let order_path = resolver.type_path(definition.order_type)?;
    let mut last = None;
    for segment in &order_path {
        let Ok(segment) = segment else { return Err(QueryError::Malformed) };
        last = Some(segment);
    }
    let order = match last {
        Some(LSB0) => BitOrder::Lsb0,
        Some(MSB0) => BitOrder::Msb0,
        Some(_) | None => return Err(QueryError::Malformed),
    };
    Ok(BitSequenceFormat { store, order })
}

// laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
/// Returns the types of the `count` parts of a storage key of type `key_ty`.
pub fn key_fields<'bytes, R: Resolver<'bytes> + ?Sized>(
    resolver: &R,
    key_ty: TypeId,
    count: usize,
) -> Result<KeyTypes<'bytes>, QueryError> {
    if count == 1 {
        return Ok(KeyTypes::Single(key_ty));
    }
    let parts = match resolver.type_def(key_ty)? {
        TypeDef::Tuple(items) if usize::try_from(items.len()) == Ok(count) => {
            KeyTypes::Items(items)
        }
        TypeDef::Composite(fields) if usize::try_from(fields.len()) == Ok(count) => {
            KeyTypes::Fields(fields)
        }
        TypeDef::Tuple(_)
        | TypeDef::Composite(_)
        | TypeDef::Variant(_)
        | TypeDef::Sequence(_)
        | TypeDef::Array { len: _, ty: _ }
        | TypeDef::Primitive(_)
        | TypeDef::Compact(_)
        | TypeDef::BitSequence(_) => return Err(QueryError::Malformed),
    };
    Ok(parts)
}

/// Maps a failed lookup to a failed primitive resolution.
const fn looked_up(failure: QueryError) -> PrimitiveError {
    match failure {
        QueryError::Malformed => PrimitiveError::Malformed,
        QueryError::UnknownType => PrimitiveError::UnknownType,
    }
}
