//! Compile-time registry input for prefix decoding of admitted scale-info types.

use crate::cast;
use crate::decode::{FixedSizeError, QueryError};
use crate::depth::Depth;
use crate::registry::bits::BitSequenceDef;
use crate::registry::path::Path;
use crate::registry::sequence::{Counted, Element};
use crate::registry::variant::Variants;
use crate::registry::{PortableType, Primitive, TypeDef, TypeForm, TypeId};
use crate::value::Resolver;

/// A counted sequence within the registry's byte slice, without its compact count.
#[derive(Debug, Clone, Copy)]
pub struct Records {
    /// Offset of the first byte.
    pub start: u32,
    /// Offset one past the last byte.
    pub end: u32,
    /// Number of records.
    pub count: u32,
}

impl Records {
    /// Returns this range of the shared wire byte slice.
    fn bytes(self, base: &[u8]) -> Result<&[u8], QueryError> {
        let range = cast::widen_u32_to_usize(self.start)..cast::widen_u32_to_usize(self.end);
        base.get(range).ok_or(QueryError::Malformed)
    }

    /// Borrows the prevalidated records at this range.
    fn borrow<'bytes, T: Element<'bytes>>(
        self,
        bytes: &'bytes [u8],
        context: T::Context,
    ) -> Result<Counted<'bytes, T>, QueryError> {
        let records = self.bytes(bytes)?;
        Ok(Counted::from_parts(self.count, records, context))
    }
}

/// A scale-info definition in a static registry.
#[derive(Debug, Clone, Copy)]
pub enum Definition {
    /// The wire fields of a composite.
    Composite(Records),
    /// The wire variants of an enum.
    Variant(Records),
    /// The type of the elements of a sequence.
    Sequence(TypeId),
    /// A fixed-length array.
    Array {
        /// Number of elements.
        len: u32,
        /// Type of the elements.
        ty: TypeId,
    },
    /// The wire type ids of a tuple.
    Tuple(Records),
    /// A primitive.
    Primitive(Primitive),
    /// A compact of the inner type.
    Compact(TypeId),
    /// The store and order types of a bit sequence.
    BitSequence(BitSequenceDef),
}

/// The data of one original type and its precomputed zero-width fact.
#[derive(Debug, Clone, Copy)]
pub struct Entry {
    /// The wire path segments.
    pub path: Records,
    /// The type definition.
    pub definition: Definition,
    /// Required child depth of a zero-width type, or `None` for other types.
    pub zero_depth: Option<u8>,
}

/// A subset of an admitted registry with original type ids and a shared wire byte slice.
///
/// The ids are unique and increasing. Their corresponding entries hold definitions, zero-width
/// facts and exact ranges of counted sequences from the admitted source.
#[derive(Debug)]
pub struct StaticRegistry<'bytes> {
    /// The bounds of type ids in the source registry.
    type_count: u32,
    /// Original ids of the entries.
    ids: &'bytes [TypeId],
    /// Entries present in this subset.
    entries: &'bytes [Entry],
    /// Contiguous wire records.
    bytes: &'bytes [u8],
}

impl<'bytes> StaticRegistry<'bytes> {
    /// Borrows entries and their counted records from an admitted source of `type_count` types.
    pub const fn new<const N: usize>(
        type_count: u32,
        ids: &'bytes [TypeId; N],
        entries: &'bytes [Entry; N],
        bytes: &'bytes [u8],
    ) -> Self {
        Self { type_count, ids, entries, bytes }
    }

    /// Finds the entry for an original type id.
    fn entry(&self, id: TypeId) -> Option<&Entry> {
        let index = self.ids.partition_point(|&candidate| candidate < id);
        if self.ids.get(index) != Some(&id) {
            return None;
        }
        self.entries.get(index)
    }

    /// Resolves a definition against the shared byte slice.
    fn definition(&self, definition: Definition) -> Result<TypeDef<'bytes>, QueryError> {
        let bytes = self.bytes;
        let type_count = self.type_count;
        let definition = match definition {
            Definition::Composite(fields) => {
                TypeDef::Composite(fields.borrow(bytes, TypeForm::Registry(type_count))?)
            }
            Definition::Variant(variants) => {
                TypeDef::Variant(Variants::Wire(variants.borrow(bytes, type_count)?))
            }
            Definition::Sequence(ty) => TypeDef::Sequence(ty),
            Definition::Array { len, ty } => TypeDef::Array { len, ty },
            Definition::Tuple(items) => {
                TypeDef::Tuple(items.borrow(bytes, TypeForm::Registry(type_count))?)
            }
            Definition::Primitive(primitive) => TypeDef::Primitive(primitive),
            Definition::Compact(ty) => TypeDef::Compact(ty),
            Definition::BitSequence(bits) => TypeDef::BitSequence(bits),
        };
        Ok(definition)
    }
}

impl<'bytes> Resolver<'bytes> for StaticRegistry<'bytes> {
    // laws: unverified -- searches sorted table via core::slice::binary_search_by
    fn portable_type(&self, id: TypeId) -> Result<PortableType<'bytes>, QueryError> {
        let entry = self.entry(id).ok_or(QueryError::UnknownType)?;
        let path = entry.path.borrow(self.bytes, ())?;
        Ok(PortableType { type_id: id, path, type_def: self.definition(entry.definition)? })
    }

    // laws: unverified -- searches sorted table via core::slice::binary_search_by
    fn type_def(&self, id: TypeId) -> Result<TypeDef<'bytes>, QueryError> {
        self.definition(self.entry(id).ok_or(QueryError::UnknownType)?.definition)
    }

    fn cursor_base(&self) -> &'bytes [u8] {
        self.bytes
    }

    fn type_bound(&self) -> Option<u32> {
        Some(self.type_count)
    }

    // laws: unverified -- searches sorted table via core::slice::binary_search_by
    fn zero_sized(&self, id: TypeId, depth: Depth) -> Result<bool, FixedSizeError> {
        let entry = self.entry(id).ok_or(FixedSizeError::UnknownType)?;
        let Some(required) = entry.zero_depth else { return Ok(false) };
        if depth.require(required).is_err() {
            return Err(FixedSizeError::NestingTooDeep);
        }
        Ok(true)
    }

    // laws: unverified -- searches sorted table via core::slice::binary_search_by
    fn type_path(&self, id: TypeId) -> Result<Path<'bytes>, QueryError> {
        let entry = self.entry(id).ok_or(QueryError::UnknownType)?;
        entry.path.borrow(self.bytes, ())
    }

    // laws: unverified -- returns dynamic Resolver trait object outside SMT subset
    #[inline]
    fn as_dyn(&self) -> Option<&dyn Resolver<'bytes>> {
        Some(self)
    }
}

#[cfg(test)]
mod tests;
