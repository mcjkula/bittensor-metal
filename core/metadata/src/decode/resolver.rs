//! The decoded metadata as a [`Resolver`]: the type tables answer every question, and the
//! metadata adds what zero-sized values reach.

use crate::cast;
use crate::decode::open::{Metadata, MetadataView};
use crate::decode::resolve::TypeTables;
use crate::decode::{self, FixedSizeError, QueryError};
use crate::depth::Depth;
use crate::registry::bits::BitSequenceDef;
use crate::registry::field::Field;
use crate::registry::path::Path;
use crate::registry::wire::ViewError;
use crate::registry::{PortableType, Primitive, TypeDef, TypeId, TypeKind};
use crate::value::{ChildrenError, CursorDefinition, IndexedChildren, Resolver};

impl<'tables> Resolver<'tables> for TypeTables<'tables> {
    // laws: unverified -- indexes slice tail via core::slice::get
    fn portable_type(&self, id: TypeId) -> Result<PortableType<'tables>, QueryError> {
        Self::resolve(self, id)
    }

    // laws: unverified -- decodes workspace type summary record via slice prefix split
    fn type_def(&self, id: TypeId) -> Result<TypeDef<'tables>, QueryError> {
        Self::resolve_definition(self, id)
    }

    fn cursor_base(&self) -> &'tables [u8] {
        self.bytes
    }

    fn type_bound(&self) -> Option<u32> {
        Some(self.type_count)
    }

    // laws: unverified -- decodes workspace type summary record via slice prefix split
    fn zero_sized(&self, id: TypeId, depth: Depth) -> Result<bool, FixedSizeError> {
        Self::zero_sized_at_depth(self, id, depth)
    }

    // laws: unverified -- decodes workspace type summary record via slice prefix split
    fn cursor_definition(&self, id: TypeId) -> Result<CursorDefinition<'tables>, QueryError> {
        let index = self.index(id)?;
        let summary = self.summary(index).map_err(decode::unreadable)?;
        let children = IndexedChildren {
            start: cast::widen_u32_to_usize(summary.data1),
            count: summary.data0,
        };
        let definition = match summary.kind {
            TypeKind::Composite => CursorDefinition::IndexedComposite(children),
            TypeKind::Tuple => CursorDefinition::IndexedTuple(children),
            TypeKind::Primitive => {
                let primitive =
                    u8::try_from(summary.data0).ok().and_then(Primitive::try_from_index);
                let Some(primitive) = primitive else { return Err(QueryError::Malformed) };
                CursorDefinition::Primitive(primitive)
            }
            TypeKind::Variant
            | TypeKind::Sequence
            | TypeKind::Array
            | TypeKind::Compact
            | TypeKind::BitSequence => {
                CursorDefinition::Standard(self.definition_of(index, &summary)?)
            }
        };
        Ok(definition)
    }

    // laws: unverified -- indexes slice tail via core::slice::get
    fn cursor_child(&self, index: usize) -> Result<Field<'tables>, ChildrenError> {
        self.child_at(index).map_err(unindexed)
    }

    fn cursor_child_type(&self, index: usize) -> Result<TypeId, QueryError> {
        self.child_type_at(index).map_err(decode::unreadable)
    }

    fn cursor_children(&self, children: IndexedChildren) -> Result<IndexedChildren, ChildrenError> {
        let end = children.start.checked_add(cast::widen_u32_to_usize(children.count));
        if end.is_none_or(|last| last > self.children.len()) {
            return Err(ChildrenError::Malformed);
        }
        Ok(children)
    }

    // laws: unverified -- indexes slice tail via core::slice::get
    fn type_path(&self, id: TypeId) -> Result<Path<'tables>, QueryError> {
        Self::path(self, id)
    }

    // laws: unverified -- returns dynamic Resolver trait object outside SMT subset
    #[inline]
    fn as_dyn(&self) -> Option<&dyn Resolver<'tables>> {
        Some(self)
    }
}

impl<'metadata> Resolver<'metadata> for MetadataView<'metadata, '_> {
    // laws: unverified -- indexes slice subrange via core::slice::get
    fn portable_type(&self, id: TypeId) -> Result<PortableType<'metadata>, QueryError> {
        Self::resolve(*self, id)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    fn type_def(&self, id: TypeId) -> Result<TypeDef<'metadata>, QueryError> {
        Self::resolve_definition(*self, id)
    }

    fn cursor_base(&self) -> &'metadata [u8] {
        Self::bytes(*self)
    }

    fn type_bound(&self) -> Option<u32> {
        Some(Self::type_count(*self))
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    fn zero_sized(&self, id: TypeId, depth: Depth) -> Result<bool, FixedSizeError> {
        Self::zero_sized_at_depth(*self, id, depth)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    fn zero_reach(&self, source: TypeId, target: TypeId) -> Result<Option<bool>, QueryError> {
        Self::zero_contains(*self, source, target)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    fn cursor_definition(&self, id: TypeId) -> Result<CursorDefinition<'metadata>, QueryError> {
        let summary = self.summary_of(id)?;
        let children = IndexedChildren {
            start: cast::widen_u32_to_usize(summary.data1),
            count: summary.data0,
        };
        let type_count = self.type_count();
        let definition = match summary.kind {
            TypeKind::Composite => CursorDefinition::IndexedComposite(children),
            TypeKind::Tuple => CursorDefinition::IndexedTuple(children),
            TypeKind::Primitive => {
                let primitive =
                    u8::try_from(summary.data0).ok().and_then(Primitive::try_from_index);
                let Some(primitive) = primitive else { return Err(QueryError::Malformed) };
                CursorDefinition::Primitive(primitive)
            }
            TypeKind::Sequence => {
                if summary.data0 >= type_count {
                    return Err(QueryError::Malformed);
                }
                CursorDefinition::Standard(TypeDef::Sequence(TypeId::new(summary.data0)))
            }
            TypeKind::Array => {
                if summary.data1 >= type_count {
                    return Err(QueryError::Malformed);
                }
                CursorDefinition::Standard(TypeDef::Array {
                    len: summary.data0,
                    ty: TypeId::new(summary.data1),
                })
            }
            TypeKind::Compact => {
                if summary.data0 >= type_count {
                    return Err(QueryError::Malformed);
                }
                CursorDefinition::Standard(TypeDef::Compact(TypeId::new(summary.data0)))
            }
            TypeKind::BitSequence => {
                if summary.data0 >= type_count || summary.data1 >= type_count {
                    return Err(QueryError::Malformed);
                }
                CursorDefinition::Standard(TypeDef::BitSequence(BitSequenceDef {
                    store_type: TypeId::new(summary.data0),
                    order_type: TypeId::new(summary.data1),
                }))
            }
            TypeKind::Variant => {
                CursorDefinition::Standard(self.type_tables()?.definition_of(id.index(), &summary)?)
            }
        };
        Ok(definition)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    fn cursor_child(&self, index: usize) -> Result<Field<'metadata>, ChildrenError> {
        self.cursor_child_at(index).map_err(unindexed)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    fn cursor_child_type(&self, index: usize) -> Result<TypeId, QueryError> {
        self.cursor_child_type_at(index).map_err(decode::unreadable)
    }

    fn cursor_children(&self, children: IndexedChildren) -> Result<IndexedChildren, ChildrenError> {
        let end = children.start.checked_add(cast::widen_u32_to_usize(children.count));
        if end.is_none_or(|last| last > self.child_count()) {
            return Err(ChildrenError::Malformed);
        }
        Ok(children)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    fn type_path(&self, id: TypeId) -> Result<Path<'metadata>, QueryError> {
        Self::path(*self, id)
    }

    // laws: unverified -- returns dynamic Resolver trait object outside SMT subset
    #[inline]
    fn as_dyn(&self) -> Option<&dyn Resolver<'metadata>> {
        Some(self)
    }
}

impl<'metadata> Resolver<'metadata> for Metadata<'metadata> {
    // laws: unverified -- indexes slice subrange via core::slice::get
    fn portable_type(&self, id: TypeId) -> Result<PortableType<'metadata>, QueryError> {
        self.view().portable_type(id)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    fn type_def(&self, id: TypeId) -> Result<TypeDef<'metadata>, QueryError> {
        self.view().type_def(id)
    }

    fn cursor_base(&self) -> &'metadata [u8] {
        self.bytes()
    }

    fn type_bound(&self) -> Option<u32> {
        Some(Self::type_count(self))
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    fn zero_sized(&self, id: TypeId, depth: Depth) -> Result<bool, FixedSizeError> {
        self.view().zero_sized(id, depth)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    fn zero_reach(&self, source: TypeId, target: TypeId) -> Result<Option<bool>, QueryError> {
        self.view().zero_reach(source, target)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    fn cursor_definition(&self, id: TypeId) -> Result<CursorDefinition<'metadata>, QueryError> {
        self.view().cursor_definition(id)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    fn cursor_child(&self, index: usize) -> Result<Field<'metadata>, ChildrenError> {
        self.view().cursor_child(index)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    fn cursor_child_type(&self, index: usize) -> Result<TypeId, QueryError> {
        self.view().cursor_child_type(index)
    }

    fn cursor_children(&self, children: IndexedChildren) -> Result<IndexedChildren, ChildrenError> {
        self.view().cursor_children(children)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    fn type_path(&self, id: TypeId) -> Result<Path<'metadata>, QueryError> {
        self.view().type_path(id)
    }

    // laws: unverified -- returns dynamic Resolver trait object outside SMT subset
    #[inline]
    fn as_dyn(&self) -> Option<&dyn Resolver<'metadata>> {
        Some(self)
    }
}

/// Maps an unreadable indexed child to a rejected one.
const fn unindexed(_: ViewError) -> ChildrenError {
    ChildrenError::Malformed
}
