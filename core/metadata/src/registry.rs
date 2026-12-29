//! The scale-info portable registry of a metadata: type ids, definitions, fields and variants.
//!
//! frame-metadata calls the field that holds this registry `types`. Every view here borrows the
//! metadata bytes and reads them in place.

use crate::cast;
use crate::registry::bits::BitSequenceDef;
use crate::registry::field::Fields;
use crate::registry::path::Path;
use crate::registry::sequence::{Counted, Element};
use crate::registry::variant::Variants;
use crate::registry::wire::ViewError;

pub mod bits;
pub mod field;
pub(crate) mod name;
pub mod path;
pub mod portable;
pub mod reference;
pub mod sequence;
pub mod static_registry;
pub mod variant;
pub mod wire;

/// Every primitive, at its wire index.
const PRIMITIVES: &[Primitive] = &[
    Primitive::Bool,
    Primitive::Char,
    Primitive::Str,
    Primitive::U8,
    Primitive::U16,
    Primitive::U32,
    Primitive::U64,
    Primitive::U128,
    Primitive::U256,
    Primitive::I8,
    Primitive::I16,
    Primitive::I32,
    Primitive::I64,
    Primitive::I128,
    Primitive::I256,
];

/// Bytes of a 256-bit integer.
const U256_BYTES: usize = 2 * size_of::<u128>();

/// Every definition kind, at its wire index.
const KINDS: &[TypeKind] = &[
    TypeKind::Composite,
    TypeKind::Variant,
    TypeKind::Sequence,
    TypeKind::Array,
    TypeKind::Tuple,
    TypeKind::Primitive,
    TypeKind::Compact,
    TypeKind::BitSequence,
];

/// Bytes of a type id stored in the workspace.
pub(crate) const TYPE_ID_BYTES: usize = 4;

/// The type ids of a tuple, read in place.
pub type TypeIds<'bytes> = Counted<'bytes, TypeId>;

/// Identifies one type of the registry: its position among the registry's types.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct TypeId(u32);

const _: () = assert!(
    size_of::<TypeId>() == size_of::<u32>() && align_of::<TypeId>() == align_of::<u32>(),
    "a type id is kept as its 32-bit position",
);

impl TypeId {
    /// The type at position `id`.
    #[must_use]
    pub const fn new(id: u32) -> Self {
        Self(id)
    }

    /// Returns the position of the type.
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0
    }

    /// Returns the position of the type as an index.
    pub(crate) const fn index(self) -> usize {
        cast::widen_u32_to_usize(self.0)
    }
}

impl Element<'_> for TypeId {
    type Context = TypeForm;
    type Error = ViewError;
    const MALFORMED: ViewError = ViewError::Malformed;

    // laws: unverified -- splits input byte slice prefix via core::slice::split_first
    fn decode(input: &[u8], context: TypeForm) -> Result<(Self, &[u8]), ViewError> {
        match context {
            TypeForm::Registry(type_count) => wire::type_id(input, type_count),
            TypeForm::Proof(synthetic_start) => reference::type_id(input, synthetic_start),
        }
    }
}

/// How a field or tuple item names its type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TypeForm {
    /// A type id of a registry of this many types.
    Registry(u32),
    /// An RFC-0078 type reference, whose synthetic types start at this id.
    Proof(u32),
}

/// Type ids stored in the workspace, four little-endian bytes each.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StoredTypeIds<'bytes>(&'bytes [[u8; TYPE_ID_BYTES]]);

impl<'bytes> StoredTypeIds<'bytes> {
    /// No type id.
    pub(crate) const EMPTY: Self = Self(&[]);

    /// The type ids `ids` holds.
    pub(crate) const fn new(ids: &'bytes [[u8; TYPE_ID_BYTES]]) -> Self {
        Self(ids)
    }

    /// Returns the number of type ids.
    #[must_use]
    pub const fn len(self) -> usize {
        self.0.len()
    }

    /// Returns whether there is no type id.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.0.is_empty()
    }

    /// Returns the type id at `position`.
    #[must_use]
    pub fn get(self, position: usize) -> Option<TypeId> {
        let &wire = self.0.get(position)?;
        Some(TypeId(u32::from_le_bytes(wire)))
    }

    /// Returns an iterator over the type ids.
    #[must_use]
    pub const fn iter(self) -> StoredTypeIdIter<'bytes> {
        StoredTypeIdIter(self.0)
    }

    /// Returns the type ids from `start` up to `end`.
    pub(crate) fn range(self, start: usize, end: usize) -> Result<Self, ViewError> {
        let Some(ids) = self.0.get(start..end) else { return Err(ViewError::Malformed) };
        Ok(Self(ids))
    }
}

impl<'bytes> IntoIterator for StoredTypeIds<'bytes> {
    type Item = TypeId;
    type IntoIter = StoredTypeIdIter<'bytes>;

    fn into_iter(self) -> StoredTypeIdIter<'bytes> {
        self.iter()
    }
}

/// Iterator over [`StoredTypeIds`], returned by [`StoredTypeIds::iter`].
#[derive(Debug, Clone)]
pub struct StoredTypeIdIter<'bytes>(&'bytes [[u8; TYPE_ID_BYTES]]);

impl Iterator for StoredTypeIdIter<'_> {
    type Item = TypeId;

    // laws: unverified -- splits input byte slice prefix via core::slice::split_first
    fn next(&mut self) -> Option<TypeId> {
        let (&wire, rest) = self.0.split_first()?;
        self.0 = rest;
        Some(TypeId(u32::from_le_bytes(wire)))
    }
}

/// A primitive type of scale-info, by its wire index.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Primitive {
    /// A boolean byte.
    Bool = 0,
    /// A Unicode scalar value in four bytes.
    Char = 1,
    /// A UTF-8 string.
    Str = 2,
    /// An unsigned 8-bit integer.
    U8 = 3,
    /// An unsigned 16-bit integer.
    U16 = 4,
    /// An unsigned 32-bit integer.
    U32 = 5,
    /// An unsigned 64-bit integer.
    U64 = 6,
    /// An unsigned 128-bit integer.
    U128 = 7,
    /// An unsigned 256-bit integer.
    U256 = 8,
    /// A signed 8-bit integer.
    I8 = 9,
    /// A signed 16-bit integer.
    I16 = 10,
    /// A signed 32-bit integer.
    I32 = 11,
    /// A signed 64-bit integer.
    I64 = 12,
    /// A signed 128-bit integer.
    I128 = 13,
    /// A signed 256-bit integer.
    I256 = 14,
}

impl Primitive {
    /// Returns the primitive with wire index `index`.
    #[must_use]
    pub fn try_from_index(index: u8) -> Option<Self> {
        PRIMITIVES.get(usize::from(index)).copied()
    }

    /// Returns the wire index of the primitive.
    pub(crate) const fn code(self) -> u8 {
        #[expect(
            clippy::as_conversions,
            reason = "const fn: the discriminant of a fieldless enum is its wire index"
        )]
        let code = self as u8;
        code
    }

    /// Returns the fixed SCALE width in bytes, or `None` for `str`.
    #[must_use]
    pub const fn encoded_len(self) -> Option<usize> {
        match self {
            Self::Bool | Self::U8 | Self::I8 => Some(size_of::<u8>()),
            Self::U16 | Self::I16 => Some(size_of::<u16>()),
            Self::Char | Self::U32 | Self::I32 => Some(size_of::<u32>()),
            Self::U64 | Self::I64 => Some(size_of::<u64>()),
            Self::U128 | Self::I128 => Some(size_of::<u128>()),
            Self::U256 | Self::I256 => Some(U256_BYTES),
            Self::Str => None,
        }
    }
}

/// The kind of a type definition, by its wire index.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TypeKind {
    /// A struct of fields.
    Composite = 0,
    /// An enum of variants.
    Variant = 1,
    /// A sequence of one element type.
    Sequence = 2,
    /// An array of fixed length.
    Array = 3,
    /// A tuple of types.
    Tuple = 4,
    /// A primitive.
    Primitive = 5,
    /// A compact integer.
    Compact = 6,
    /// A bit sequence.
    BitSequence = 7,
}

impl TypeKind {
    /// Returns the kind with wire index `index`.
    #[must_use]
    pub fn try_from_index(index: u8) -> Option<Self> {
        KINDS.get(usize::from(index)).copied()
    }

    /// Returns the wire index of the kind.
    pub(crate) const fn code(self) -> u8 {
        #[expect(
            clippy::as_conversions,
            reason = "const fn: the discriminant of a fieldless enum is its wire index"
        )]
        let code = self as u8;
        code
    }
}

// laws: unverified -- derived Debug and PartialEq format or compare borrowed slices
/// A type definition of the registry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypeDef<'bytes> {
    /// A struct of fields.
    Composite(Fields<'bytes>),
    /// An enum of variants.
    Variant(Variants<'bytes>),
    /// A sequence of one element type.
    Sequence(TypeId),
    /// An array of fixed length.
    Array {
        /// Number of elements.
        len: u32,
        /// Type of each element.
        ty: TypeId,
    },
    /// A tuple of types.
    Tuple(TypeIds<'bytes>),
    /// A primitive.
    Primitive(Primitive),
    /// A compact integer of the inner type.
    Compact(TypeId),
    /// A bit sequence.
    BitSequence(BitSequenceDef),
}

impl TypeDef<'_> {
    /// Returns the kind of the definition.
    #[must_use]
    pub const fn kind(&self) -> TypeKind {
        match self {
            Self::Composite(_) => TypeKind::Composite,
            Self::Variant(_) => TypeKind::Variant,
            Self::Sequence(_) => TypeKind::Sequence,
            Self::Array { len: _, ty: _ } => TypeKind::Array,
            Self::Tuple(_) => TypeKind::Tuple,
            Self::Primitive(_) => TypeKind::Primitive,
            Self::Compact(_) => TypeKind::Compact,
            Self::BitSequence(_) => TypeKind::BitSequence,
        }
    }
}

// laws: unverified -- derived Debug and PartialEq format or compare borrowed slices
/// One type of the registry: its id, its path and its definition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PortableType<'bytes> {
    /// Id of the type.
    pub type_id: TypeId,
    /// Path of the type in its source.
    pub path: Path<'bytes>,
    /// Definition of the type.
    pub type_def: TypeDef<'bytes>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counted_type_ids_retain_canonical_bounds_and_exact_borrowed_extents() {
        let encoded = [8_u8, 0, 4, 0xA5];
        let (sequence, rest) = TypeIds::decode(&encoded, TypeForm::Registry(2)).unwrap();
        assert_eq!(sequence.bytes(), &encoded[1..3]);
        assert_eq!(sequence.bytes().as_ptr(), encoded[1..].as_ptr());
        assert_eq!(rest, &[0xA5]);
        let mut items = sequence.iter();
        assert_eq!(items.next(), Some(Ok(TypeId::new(0))));
        assert_eq!(items.next(), Some(Ok(TypeId::new(1))));
        assert_eq!(items.next(), None);
        for length in 0..3 {
            assert_eq!(
                TypeIds::decode(&encoded[..length], TypeForm::Registry(2)),
                Err(ViewError::Malformed)
            );
        }
        for bytes in [&[1_u8, 0][..], &[4, 1, 0], &[4, 8]] {
            assert_eq!(TypeIds::decode(bytes, TypeForm::Registry(2)), Err(ViewError::Malformed));
        }
    }

    #[test]
    fn every_primitive_index_has_a_primitive_up_to_fourteen() {
        for index in 0..=u8::MAX {
            assert_eq!(Primitive::try_from_index(index).is_some(), index <= 14);
        }
        assert_eq!(Primitive::try_from_index(14), Some(Primitive::I256));
        assert_eq!(Primitive::try_from_index(15), None);
    }

    #[test]
    fn every_kind_index_has_a_kind_up_to_seven() {
        for index in 0..=u8::MAX {
            assert_eq!(TypeKind::try_from_index(index).is_some(), index <= 7);
        }
    }
}
