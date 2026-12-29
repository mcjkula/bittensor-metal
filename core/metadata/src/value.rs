//! Values of registry types, read in place.
//!
//! A value is read against a [`Resolver`]: the decoded metadata or any other registry that
//! answers the same questions. The walk in [`walk`] visits a value's types depth first with an
//! explicit stack of child cursors, one per level, so its depth is bounded by the nesting limit
//! and not by the call stack.

use core::error::Error;
use core::fmt;

use bittensor_scale::{compact, primitive};

use crate::decode::{FixedSizeError, QueryError};
use crate::depth::Depth;
use crate::query::{self, PrimitiveError};
use crate::registry::bits::{self, BitSequenceDef, BitSequenceFormat};
use crate::registry::field::Field;
use crate::registry::path::Path;
use crate::registry::variant::Variants;
use crate::registry::wire::{self, ViewError};
use crate::registry::{PortableType, Primitive, TypeDef, TypeId};

const _: Option<&dyn Resolver<'_>> = None;

#[cfg(test)]
pub(crate) mod tests;
pub mod walk;

/// Bytes of a `u128` or `i128`.
pub const BYTES_128: usize = 16;

/// Bytes of a `u256` or `i256`.
pub const BYTES_256: usize = 32;

/// Reasons a value walk fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WalkError {
    /// A compact wraps no compact-encodable integer.
    InvalidField,
    /// The value or the metadata is malformed.
    Malformed,
    /// The value nests deeper than the budget.
    NestingTooDeep,
    /// A type id names no type of the registry.
    UnknownType,
}

impl fmt::Display for WalkError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidField => "compact wraps no compact-encodable integer",
            Self::Malformed => "value or metadata is malformed",
            Self::NestingTooDeep => "value nesting exceeds the limit",
            Self::UnknownType => "type id names no registered type",
        })
    }
}

impl Error for WalkError {}

// laws: unverified -- derived Debug and PartialEq format or compare borrowed slices
/// How a type's children are named to a value cursor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorDefinition<'bytes> {
    /// The definition as the registry holds it.
    Standard(TypeDef<'bytes>),
    /// A primitive.
    Primitive(Primitive),
    /// A composite whose fields are a run of indexed children.
    IndexedComposite(IndexedChildren),
    /// A tuple whose items are a run of indexed children.
    IndexedTuple(IndexedChildren),
}

/// A run of indexed children in the workspace.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct IndexedChildren {
    /// Index of the first child.
    pub start: usize,
    /// Number of children.
    pub count: u32,
}

/// Reasons the indexed children of a cursor frame are rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChildrenError {
    /// The run lies outside the indexed children, or a child is unreadable.
    Malformed,
    /// The registry has no indexed children.
    Unsupported,
}

impl fmt::Display for ChildrenError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::Malformed => "indexed children are malformed",
            Self::Unsupported => "registry has no indexed children",
        })
    }
}

impl Error for ChildrenError {}

/// A type registry that values are read against.
///
/// The methods with a default describe a registry without precomputed facts: no type is known to
/// be zero-sized, wire fields carry no type bound and no indexed children exist.
pub trait Resolver<'bytes> {
    /// Returns the type `id`.
    fn portable_type(&self, id: TypeId) -> Result<PortableType<'bytes>, QueryError>;

    /// Returns the definition of `id`.
    fn type_def(&self, id: TypeId) -> Result<TypeDef<'bytes>, QueryError>;

    /// Returns the bytes in which the frames of a value cursor locate children.
    fn cursor_base(&self) -> &'bytes [u8];

    // laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
    /// Returns the number of registered types, which bounds the type ids of wire fields.
    fn type_bound(&self) -> Option<u32> {
        None
    }

    // laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
    /// Returns the first synthetic type id of an RFC-0078 proof, which its fields and tuples
    /// name types from.
    fn synthetic_start(&self) -> Option<u32> {
        None
    }

    // laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
    /// Returns whether `id` encodes in zero bytes within the budget `depth`.
    fn zero_sized(&self, id: TypeId, depth: Depth) -> Result<bool, FixedSizeError> {
        let _: (TypeId, Depth) = (id, depth);
        Ok(false)
    }

    // laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
    /// Returns whether the zero-sized `source` contains `target`, or `None` when the registry
    /// does not know.
    fn zero_reach(&self, source: TypeId, target: TypeId) -> Result<Option<bool>, QueryError> {
        let _: (TypeId, TypeId) = (source, target);
        Ok(None)
    }

    // laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
    /// Returns the definition of `id` as a value cursor reads it.
    fn cursor_definition(&self, id: TypeId) -> Result<CursorDefinition<'bytes>, QueryError> {
        Ok(CursorDefinition::Standard(self.type_def(id)?))
    }

    // laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
    /// Returns the indexed child `index`.
    fn cursor_child(&self, index: usize) -> Result<Field<'bytes>, ChildrenError> {
        let _: usize = index;
        Err(ChildrenError::Unsupported)
    }

    // laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
    /// Returns the type id of the indexed child `index`.
    fn cursor_child_type(&self, index: usize) -> Result<TypeId, QueryError> {
        match self.cursor_child(index) {
            Ok(child) => Ok(child.ty),
            Err(_) => Err(QueryError::Malformed),
        }
    }

    // laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
    /// Returns the path of `id`.
    fn type_path(&self, id: TypeId) -> Result<Path<'bytes>, QueryError> {
        Ok(self.portable_type(id)?.path)
    }

    // laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
    /// Returns this resolver as a trait object for shared non-generic dispatch.
    fn as_dyn(&self) -> Option<&dyn Resolver<'bytes>> {
        None
    }

    // laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
    /// Checks that the indexed `children` exist, and returns them.
    fn cursor_children(&self, children: IndexedChildren) -> Result<IndexedChildren, ChildrenError> {
        let _: IndexedChildren = children;
        Err(ChildrenError::Unsupported)
    }
}

/// A primitive value, borrowed from its encoding where it is a string.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scalar<'bytes> {
    /// A `bool`.
    Bool(bool),
    /// A `str`, as UTF-8 bytes.
    Str(&'bytes [u8]),
    /// A `char`.
    Char(char),
    /// A `u8`.
    U8(u8),
    /// A `u16`.
    U16(u16),
    /// A `u32`.
    U32(u32),
    /// A `u64`.
    U64(u64),
    /// A `u128`, little-endian.
    U128([u8; BYTES_128]),
    /// A `u256`, little-endian.
    U256([u8; BYTES_256]),
    /// An `i8`.
    I8(i8),
    /// An `i16`.
    I16(i16),
    /// An `i32`.
    I32(i32),
    /// An `i64`.
    I64(i64),
    /// An `i128`, little-endian two's complement.
    I128([u8; BYTES_128]),
    /// An `i256`, little-endian two's complement.
    I256([u8; BYTES_256]),
}

/// The integer a compact holds, by width; `Unit` is a compact of an empty composite or tuple.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CompactKind {
    /// A compact of a unit, which encodes in zero bytes.
    Unit,
    /// A compact `u8`.
    U8,
    /// A compact `u16`.
    U16,
    /// A compact `u32`.
    U32,
    /// A compact `u64`.
    U64,
    /// A compact `u128`.
    U128,
}

/// A compact integer and its width.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Compact {
    /// The width of the integer.
    pub kind: CompactKind,
    /// The integer; zero for a unit.
    pub value: u128,
}

/// A bit sequence, borrowed from its encoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BitSequence<'bytes> {
    /// The store and order of the bits.
    pub format: BitSequenceFormat,
    /// The type of the store.
    pub store_type: TypeId,
    /// The type of the order.
    pub order_type: TypeId,
    /// Number of bits.
    pub bit_len: u32,
    /// The stored bits.
    pub bytes: &'bytes [u8],
}

/// A bit sequence to encode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BitSequenceInput<'bytes> {
    /// Number of bits.
    pub bit_len: u32,
    /// The stored bits, in the store and order of the type.
    pub bytes: &'bytes [u8],
}

// laws: unverified -- decodes SCALE primitive via foreign bittensor_scale function
/// Decodes one primitive from the front of `input` and returns it with the rest.
pub fn decode_primitive(
    primitive: Primitive,
    input: &[u8],
) -> Result<(Scalar<'_>, &[u8]), WalkError> {
    let decoded = match primitive {
        Primitive::Bool => {
            let (value, rest) = primitive::decode_bool(input).map_err(rejected)?;
            (Scalar::Bool(value), rest)
        }
        Primitive::Char => {
            let (code, rest) = fixed::<u32>(input)?;
            let Some(character) = char::from_u32(code) else { return Err(WalkError::Malformed) };
            (Scalar::Char(character), rest)
        }
        Primitive::Str => {
            let (text, rest) = wire::text(input).map_err(viewed)?;
            (Scalar::Str(text), rest)
        }
        Primitive::U8 => wrap(fixed(input)?, Scalar::U8),
        Primitive::U16 => wrap(fixed(input)?, Scalar::U16),
        Primitive::U32 => wrap(fixed(input)?, Scalar::U32),
        Primitive::U64 => wrap(fixed(input)?, Scalar::U64),
        Primitive::U128 => wrap(fixed(input)?, Scalar::U128),
        Primitive::U256 => wrap(fixed(input)?, Scalar::U256),
        Primitive::I8 => wrap(fixed(input)?, Scalar::I8),
        Primitive::I16 => wrap(fixed(input)?, Scalar::I16),
        Primitive::I32 => wrap(fixed(input)?, Scalar::I32),
        Primitive::I64 => wrap(fixed(input)?, Scalar::I64),
        Primitive::I128 => wrap(fixed(input)?, Scalar::I128),
        Primitive::I256 => wrap(fixed(input)?, Scalar::I256),
    };
    Ok(decoded)
}

// laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
/// Decodes one compact of the type `inner` wraps, one level below `depth`.
pub fn decode_compact<'bytes, 'input, R: Resolver<'bytes> + ?Sized>(
    resolver: &R,
    inner: TypeId,
    input: &'input [u8],
    depth: Depth,
) -> Result<(Compact, &'input [u8]), WalkError> {
    if let Some(dynamic) = resolver.as_dyn() {
        return decode_compact_inner(dynamic, inner, input, depth);
    }
    decode_compact_inner(resolver, inner, input, depth)
}

/// Decodes one compact directly over `resolver` without re-checking `as_dyn`.
// reason: collapses per-resolver decode_compact instantiations into one shared
// `decode_compact_inner::<dyn Resolver>` symbol (baseline kat_runtime linked three copies
// totalling 1,374 bytes) and prevents emitting a second `decode_compact::<dyn Resolver>` wrapper.
#[inline(never)]
pub(crate) fn decode_compact_inner<'bytes, 'input, R: Resolver<'bytes> + ?Sized>(
    resolver: &R,
    inner: TypeId,
    input: &'input [u8],
    depth: Depth,
) -> Result<(Compact, &'input [u8]), WalkError> {
    decode_compact_primitive(compact_primitive_inner(resolver, inner, depth)?, input)
}

// laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
/// Returns the primitive a compact of `inner` holds, or `None` for a unit, one level below
/// `depth`.
pub fn compact_primitive<'bytes, R: Resolver<'bytes> + ?Sized>(
    resolver: &R,
    inner: TypeId,
    depth: Depth,
) -> Result<Option<Primitive>, WalkError> {
    if let Some(dynamic) = resolver.as_dyn() {
        return compact_primitive_inner(dynamic, inner, depth);
    }
    compact_primitive_inner(resolver, inner, depth)
}

/// Resolves the wrapped primitive of `inner` one level below `depth`.
// reason: collapses 3 per-resolver `compact_primitive` copies into 1 symbol on Cortex-M33.
#[inline(never)]
fn compact_primitive_inner<'bytes, R: Resolver<'bytes> + ?Sized>(
    resolver: &R,
    inner: TypeId,
    depth: Depth,
) -> Result<Option<Primitive>, WalkError> {
    let below = depth.descend().map_err(too_deep)?;
    Ok(query::resolve_primitive_inner(resolver, inner, below).map_err(unwrapped)?.primitive)
}

// laws: unverified -- decodes compact integer via foreign bittensor_scale function
/// Decodes one compact of `primitive`, where `None` is a unit that encodes in zero bytes.
pub fn decode_compact_primitive(
    primitive: Option<Primitive>,
    input: &[u8],
) -> Result<(Compact, &[u8]), WalkError> {
    let kind = compact_kind(primitive)?;
    if kind == CompactKind::Unit {
        return Ok((Compact { kind, value: 0 }, input));
    }
    let (value, rest) = compact::decode::<u128>(input).map_err(rejected)?;
    let max = match kind {
        CompactKind::U8 => u128::from(u8::MAX),
        CompactKind::U16 => u128::from(u16::MAX),
        CompactKind::U32 => u128::from(u32::MAX),
        CompactKind::U64 => u128::from(u64::MAX),
        CompactKind::U128 => u128::MAX,
        CompactKind::Unit => 0,
    };
    if value > max {
        return Err(WalkError::Malformed);
    }
    Ok((Compact { kind, value }, rest))
}

/// Returns the compact width of `primitive`, where `None` is a unit.
pub const fn compact_kind(primitive: Option<Primitive>) -> Result<CompactKind, WalkError> {
    let kind = match primitive {
        None => CompactKind::Unit,
        Some(Primitive::U8) => CompactKind::U8,
        Some(Primitive::U16) => CompactKind::U16,
        Some(Primitive::U32) => CompactKind::U32,
        Some(Primitive::U64) => CompactKind::U64,
        Some(Primitive::U128) => CompactKind::U128,
        Some(
            Primitive::Bool
            | Primitive::Char
            | Primitive::Str
            | Primitive::U256
            | Primitive::I8
            | Primitive::I16
            | Primitive::I32
            | Primitive::I64
            | Primitive::I128
            | Primitive::I256,
        ) => return Err(WalkError::InvalidField),
    };
    Ok(kind)
}

// laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
/// Decodes one bit sequence of `definition`, whose store and order the resolver names.
pub fn decode_bit_sequence<'bytes, 'input, R: Resolver<'bytes> + ?Sized>(
    resolver: &R,
    definition: BitSequenceDef,
    input: &'input [u8],
) -> Result<(BitSequence<'input>, &'input [u8]), WalkError> {
    if let Some(dynamic) = resolver.as_dyn() {
        return decode_bit_sequence_inner(dynamic, definition, input);
    }
    decode_bit_sequence_inner(resolver, definition, input)
}

/// Decodes one bit sequence directly over `resolver` without re-checking `as_dyn`.
// reason: collapses per-resolver decode_bit_sequence instantiations into one shared
// `decode_bit_sequence_inner::<dyn Resolver>` symbol (baseline kat_runtime linked three copies
// totalling 826 bytes) and avoids a second `decode_bit_sequence::<dyn Resolver>` wrapper.
#[inline(never)]
pub(crate) fn decode_bit_sequence_inner<'bytes, 'input, R: Resolver<'bytes> + ?Sized>(
    resolver: &R,
    definition: BitSequenceDef,
    input: &'input [u8],
) -> Result<(BitSequence<'input>, &'input [u8]), WalkError> {
    let format = query::bit_sequence_format_inner(resolver, definition).map_err(looked_up)?;
    decode_bit_sequence_format(format, definition, input)
}

// laws: unverified -- splits input byte slice prefix via core::slice::split_first
/// Decodes one bit sequence of `format`.
pub fn decode_bit_sequence_format(
    format: BitSequenceFormat,
    definition: BitSequenceDef,
    input: &[u8],
) -> Result<(BitSequence<'_>, &[u8]), WalkError> {
    let (bit_len, after_len) = wire::compact_u32(input).map_err(viewed)?;
    if bit_len > bits::MAX_BITS {
        return Err(WalkError::Malformed);
    }
    let (bytes, rest) = wire::take(after_len, format.byte_len(bit_len)).map_err(viewed)?;
    if !format.valid_bytes(bit_len, bytes) {
        return Err(WalkError::Malformed);
    }
    let decoded = BitSequence {
        format,
        store_type: definition.store_type,
        order_type: definition.order_type,
        bit_len,
        bytes,
    };
    Ok((decoded, rest))
}

/// Decodes one fixed-width primitive.
fn fixed<T: primitive::Primitive>(input: &[u8]) -> Result<(T, &[u8]), WalkError> {
    primitive::decode::<T>(input).map_err(rejected)
}

/// Wraps a decoded primitive in its scalar.
fn wrap<'bytes, T>(
    decoded: (T, &'bytes [u8]),
    scalar: fn(T) -> Scalar<'bytes>,
) -> (Scalar<'bytes>, &'bytes [u8]) {
    let (value, rest) = decoded;
    (scalar(value), rest)
}

/// Maps a malformed view to a malformed value.
pub(crate) const fn viewed(_: ViewError) -> WalkError {
    WalkError::Malformed
}

/// Returns the failure of a variant index an enum does not hold: a proof may leave the variant
/// out, while full metadata lists every variant.
pub(crate) const fn absent_variant(variants: &Variants<'_>) -> WalkError {
    match variants {
        Variants::Proof(_) => WalkError::UnknownType,
        Variants::Wire(_) | Variants::Indexed(_) => WalkError::Malformed,
    }
}

/// Maps a rejected primitive, length or compact to a malformed value.
pub(crate) fn rejected<T>(_: T) -> WalkError {
    WalkError::Malformed
}

/// Maps an exhausted budget to a walk that nests too deep.
pub(crate) fn too_deep<T>(_: T) -> WalkError {
    WalkError::NestingTooDeep
}

/// Maps a failed lookup to a failed walk.
pub(crate) const fn looked_up(failure: QueryError) -> WalkError {
    match failure {
        QueryError::Malformed => WalkError::Malformed,
        QueryError::UnknownType => WalkError::UnknownType,
    }
}

/// Maps a failed size lookup to a failed walk.
pub(crate) const fn sized(failure: FixedSizeError) -> WalkError {
    match failure {
        FixedSizeError::Malformed => WalkError::Malformed,
        FixedSizeError::UnknownType => WalkError::UnknownType,
        FixedSizeError::NestingTooDeep => WalkError::NestingTooDeep,
    }
}

/// Maps a failed primitive resolution under a compact to a failed walk.
const fn unwrapped(failure: PrimitiveError) -> WalkError {
    match failure {
        PrimitiveError::InvalidPrimitive => WalkError::InvalidField,
        PrimitiveError::Malformed => WalkError::Malformed,
        PrimitiveError::UnknownType => WalkError::UnknownType,
        PrimitiveError::NestingTooDeep => WalkError::NestingTooDeep,
    }
}
