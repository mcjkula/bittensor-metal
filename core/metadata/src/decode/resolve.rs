//! Type resolution over the workspace tables: a type id to its definition, path and children.

use bittensor_scale::compact;

use crate::cast;
use crate::decode::table::{self, SizeClass, TypeChild, TypeOffset, TypeSummary};
use crate::decode::{self, FixedSizeError, QueryError, VariantError};
use crate::depth::Depth;
use crate::registry::bits::BitSequenceDef;
use crate::registry::field::{Field, Fields};
use crate::registry::path::Path;
use crate::registry::sequence::Counted;
use crate::registry::variant::{self, IndexedVariants, Variant, VariantRecord, Variants};
use crate::registry::wire::{self, ViewError};
use crate::registry::{
    self, PortableType, Primitive, StoredTypeIdIter, StoredTypeIds, TypeDef, TypeForm, TypeId,
    TypeIds, TypeKind, portable,
};

/// The tables that resolve a type id: the metadata and the per-type and per-child records.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TypeTables<'tables> {
    /// The whole metadata.
    pub bytes: &'tables [u8],
    /// Number of types in the registry.
    pub type_count: u32,
    /// Where each type sits in the metadata, by type id.
    pub type_offsets: &'tables [[u8; table::TYPE_OFFSET_BYTES]],
    /// The summary of each type, by type id.
    pub summaries: &'tables [[u8; table::TYPE_SUMMARY_BYTES]],
    /// The fields and items of every composite and tuple.
    pub children: &'tables [[u8; table::TYPE_CHILD_BYTES]],
    /// One record per variant, each enum's in index order.
    pub variant_records: &'tables [[u8; variant::VARIANT_RECORD_BYTES]],
    /// The field types of every variant.
    pub variant_children: &'tables [[u8; registry::TYPE_ID_BYTES]],
}

impl<'tables> TypeTables<'tables> {
    /// Returns the position of `id`.
    pub(crate) const fn index(&self, id: TypeId) -> Result<usize, QueryError> {
        if id.get() >= self.type_count {
            return Err(QueryError::UnknownType);
        }
        Ok(id.index())
    }

    /// Returns the variants of the enum `id`.
    pub(crate) fn variants(&self, id: TypeId) -> Result<Variants<'tables>, VariantError> {
        match self.resolve_definition(id) {
            Ok(TypeDef::Variant(variants)) => Ok(variants),
            Ok(
                TypeDef::Composite(_)
                | TypeDef::Sequence(_)
                | TypeDef::Array { len: _, ty: _ }
                | TypeDef::Tuple(_)
                | TypeDef::Primitive(_)
                | TypeDef::Compact(_)
                | TypeDef::BitSequence(_),
            ) => Err(VariantError::NotVariant),
            Err(QueryError::UnknownType) => Err(VariantError::UnknownType),
            Err(QueryError::Malformed) => Err(VariantError::Malformed),
        }
    }

    /// Returns the summary of the type at `index`.
    pub(crate) fn summary(&self, index: usize) -> Result<TypeSummary, ViewError> {
        let Some(&wire) = self.summaries.get(index) else { return Err(ViewError::Malformed) };
        TypeSummary::decode(&wire)
    }

    /// Returns the type id a summary stores as `raw`.
    pub(crate) const fn summary_type_id(&self, raw: u32) -> Result<TypeId, ViewError> {
        if raw >= self.type_count {
            return Err(ViewError::Malformed);
        }
        Ok(TypeId::new(raw))
    }

    /// Returns the composite field or tuple item record at `index`.
    pub(crate) fn child_at(&self, index: usize) -> Result<Field<'tables>, ViewError> {
        let Some(&wire) = self.children.get(index) else { return Err(ViewError::Malformed) };
        TypeChild::from_wire(wire).to_field(self.bytes)
    }

    /// Returns only the type id of the composite field or tuple item at `index`.
    pub(crate) fn child_type_at(&self, index: usize) -> Result<TypeId, ViewError> {
        let Some(&wire) = self.children.get(index) else { return Err(ViewError::Malformed) };
        Ok(TypeId::new(TypeChild::from_wire(wire).type_id))
    }

    /// Returns the field type id at `index` in the flat variant-children table.
    pub(crate) fn variant_child_type_at(&self, index: usize) -> Result<TypeId, ViewError> {
        let Some(&wire) = self.variant_children.get(index) else {
            return Err(ViewError::Malformed);
        };
        Ok(TypeId::new(u32::from_le_bytes(wire)))
    }

    /// Returns the total number of fields across all variants of the enum described by `summary`.
    pub(crate) fn variant_child_count(&self, summary: &TypeSummary) -> Result<u32, ViewError> {
        let start = cast::widen_u32_to_usize(summary.data1);
        let end = start
            .checked_add(cast::widen_u32_to_usize(summary.data0))
            .ok_or(ViewError::Malformed)?;
        let records = self.variant_records.get(start..end).ok_or(ViewError::Malformed)?;
        let mut total: u32 = 0;
        for &wire in records {
            let offset = cast::widen_u32_to_usize(VariantRecord::from_wire(wire).byte_offset());
            let bytes = self.bytes.get(offset..).ok_or(ViewError::Malformed)?;
            let (_, rest) = wire::bytes(bytes)?;
            let (count, _) = wire::length(rest)?;
            total = total.checked_add(count).ok_or(ViewError::Malformed)?;
        }
        let child_end = summary
            .data2
            .checked_add(cast::widen_u32_to_usize(total))
            .ok_or(ViewError::Malformed)?;
        if child_end > self.variant_children.len() {
            return Err(ViewError::Malformed);
        }
        Ok(total)
    }

    /// Returns the type of child `index` of `summary`, as the fixed-size analysis follows it: the
    /// element of an array, or a field or item of a composite or tuple.
    pub(crate) fn fixed_child(
        &self,
        summary: &TypeSummary,
        index: u32,
    ) -> Result<usize, ViewError> {
        if summary.kind == TypeKind::Array {
            return Ok(self.summary_type_id(summary.data1)?.index());
        }
        if index >= summary.data0 {
            return Err(ViewError::Malformed);
        }
        let Some(position) = summary.data1.checked_add(index) else {
            return Err(ViewError::Malformed);
        };
        let child_ty = self.child_type_at(cast::widen_u32_to_usize(position))?;
        Ok(self.summary_type_id(child_ty.get())?.index())
    }

    /// Returns the definition of `id`, with its variants indexed.
    pub(crate) fn resolve_definition(&self, id: TypeId) -> Result<TypeDef<'tables>, QueryError> {
        let index = self.index(id)?;
        let summary = self.summary(index).map_err(decode::unreadable)?;
        self.definition_of(index, &summary)
    }

    /// Returns the definition of the type at `index`, whose summary is `summary`, with its
    /// variants indexed.
    pub(crate) fn definition_of(
        &self,
        index: usize,
        summary: &TypeSummary,
    ) -> Result<TypeDef<'tables>, QueryError> {
        let definition = match summary.kind {
            TypeKind::Composite => {
                let definition = self.definition_bytes(index).map_err(decode::unreadable)?;
                TypeDef::Composite(Fields::from_parts(
                    summary.data0,
                    collection_payload(definition, summary.data0).map_err(decode::unreadable)?,
                    TypeForm::Registry(self.type_count),
                ))
            }
            TypeKind::Variant => {
                let definition = self.definition_bytes(index).map_err(decode::unreadable)?;
                let wire = Counted::from_parts(
                    summary.data0,
                    collection_payload(definition, summary.data0).map_err(decode::unreadable)?,
                    self.type_count,
                );
                TypeDef::Variant(Variants::Indexed(
                    self.indexed_variants(summary, &wire).map_err(decode::unreadable)?,
                ))
            }
            TypeKind::Sequence => {
                TypeDef::Sequence(self.summary_type_id(summary.data0).map_err(decode::unreadable)?)
            }
            TypeKind::Array => TypeDef::Array {
                len: summary.data0,
                ty: self.summary_type_id(summary.data1).map_err(decode::unreadable)?,
            },
            TypeKind::Tuple => {
                let definition = self.definition_bytes(index).map_err(decode::unreadable)?;
                TypeDef::Tuple(TypeIds::from_parts(
                    summary.data0,
                    collection_payload(definition, summary.data0).map_err(decode::unreadable)?,
                    TypeForm::Registry(self.type_count),
                ))
            }
            TypeKind::Primitive => TypeDef::Primitive(primitive(summary)?),
            TypeKind::Compact => {
                TypeDef::Compact(self.summary_type_id(summary.data0).map_err(decode::unreadable)?)
            }
            TypeKind::BitSequence => TypeDef::BitSequence(BitSequenceDef {
                store_type: self.summary_type_id(summary.data0).map_err(decode::unreadable)?,
                order_type: self.summary_type_id(summary.data1).map_err(decode::unreadable)?,
            }),
        };
        Ok(definition)
    }

    /// Returns the path of `id`.
    pub(crate) fn path(&self, id: TypeId) -> Result<Path<'tables>, QueryError> {
        let index = self.index(id)?;
        let offset = self.type_offset(index).map_err(decode::unreadable)?.entry_offset;
        let Some(entry) = self.bytes.get(cast::widen_u32_to_usize(offset)..) else {
            return Err(QueryError::Malformed);
        };
        let (header, _) = portable::decode_header(entry).map_err(decode::unreadable)?;
        if header.type_id != id {
            return Err(QueryError::Malformed);
        }
        Ok(header.path)
    }

    /// Returns the type `id`: its path and definition, with its variants as the wire sequence.
    pub(crate) fn resolve(&self, id: TypeId) -> Result<PortableType<'tables>, QueryError> {
        let path = self.path(id)?;
        let type_def = match self.resolve_definition(id)? {
            TypeDef::Variant(Variants::Indexed(indexed)) => {
                TypeDef::Variant(Variants::Wire(indexed.wire()))
            }
            other @ (TypeDef::Variant(Variants::Wire(_) | Variants::Proof(_))
            | TypeDef::Composite(_)
            | TypeDef::Sequence(_)
            | TypeDef::Array { len: _, ty: _ }
            | TypeDef::Tuple(_)
            | TypeDef::Primitive(_)
            | TypeDef::Compact(_)
            | TypeDef::BitSequence(_)) => other,
        };
        Ok(PortableType { type_id: id, path, type_def })
    }

    /// Returns the types the type at `index` contains directly.
    pub(crate) fn child_types(&self, index: usize) -> Result<ChildTypes<'tables>, QueryError> {
        let summary = self.summary(index).map_err(decode::unreadable)?;
        self.child_types_of(index, &summary)
    }

    /// Returns the types the type at `index`, whose summary is `summary`, contains directly;
    /// the other summaries are not read.
    pub(crate) fn child_types_of(
        &self,
        index: usize,
        summary: &TypeSummary,
    ) -> Result<ChildTypes<'tables>, QueryError> {
        let mut children = ChildTypes::EMPTY;
        match summary.kind {
            TypeKind::Primitive | TypeKind::Compact | TypeKind::BitSequence => {}
            TypeKind::Sequence => {
                children.single =
                    Some(self.summary_type_id(summary.data0).map_err(decode::unreadable)?);
            }
            TypeKind::Array => {
                children.single =
                    Some(self.summary_type_id(summary.data1).map_err(decode::unreadable)?);
            }
            TypeKind::Composite | TypeKind::Tuple => {
                let start = cast::widen_u32_to_usize(summary.data1);
                let end = start.saturating_add(cast::widen_u32_to_usize(summary.data0));
                let Some(fields) = self.children.get(start..end) else {
                    return Err(QueryError::Malformed);
                };
                children.fields = fields;
            }
            TypeKind::Variant => {
                let TypeDef::Variant(Variants::Indexed(variants)) =
                    self.definition_of(index, summary)?
                else {
                    return Err(QueryError::Malformed);
                };
                children.variant_fields =
                    variants.all_child_types().map_err(decode::unreadable)?.iter();
            }
        }
        Ok(children)
    }

    /// Returns whether `id` encodes in zero bytes within the budget `depth`.
    pub(crate) fn zero_sized_at_depth(
        &self,
        id: TypeId,
        depth: Depth,
    ) -> Result<bool, FixedSizeError> {
        zero_sized_of(&self.sized_summary(id)?, depth)
    }

    /// Returns the summary of `id` for a size lookup.
    fn sized_summary(&self, id: TypeId) -> Result<TypeSummary, FixedSizeError> {
        let Ok(index) = self.index(id) else { return Err(FixedSizeError::UnknownType) };
        self.summary(index).map_err(oversized)
    }

    /// Returns the offset record of the type at `index`.
    fn type_offset(&self, index: usize) -> Result<TypeOffset, ViewError> {
        let Some(&wire) = self.type_offsets.get(index) else { return Err(ViewError::Malformed) };
        Ok(TypeOffset::from_wire(wire))
    }

    /// Returns the definition bytes of the type at `index`.
    fn definition_bytes(&self, index: usize) -> Result<&'tables [u8], ViewError> {
        let offset = self.type_offset(index)?;
        let start = cast::widen_u32_to_usize(offset.definition_offset);
        let end = cast::widen_u32_to_usize(offset.definition_end);
        let Some(definition) = self.bytes.get(start..end) else {
            return Err(ViewError::Malformed);
        };
        Ok(definition)
    }

    /// Returns the variants `wire` of the enum `summary` describes, indexed by its records.
    fn indexed_variants(
        &self,
        summary: &TypeSummary,
        wire: &Counted<'tables, Variant<'tables>>,
    ) -> Result<IndexedVariants<'tables>, ViewError> {
        let start = cast::widen_u32_to_usize(summary.data1);
        let Some(end) = start.checked_add(cast::widen_u32_to_usize(summary.data0)) else {
            return Err(ViewError::Malformed);
        };
        let Some(records) = self.variant_records.get(start..end) else {
            return Err(ViewError::Malformed);
        };
        let Some(children) = self.variant_children.get(summary.data2..) else {
            return Err(ViewError::Malformed);
        };
        Ok(IndexedVariants::new(self.bytes, wire, records, StoredTypeIds::new(children)))
    }
}

/// The types one type contains directly, returned by [`TypeTables::child_types`].
#[derive(Debug, Clone)]
pub(crate) struct ChildTypes<'tables> {
    /// The element of a sequence or array.
    single: Option<TypeId>,
    /// The fields or items of a composite or tuple.
    fields: &'tables [[u8; table::TYPE_CHILD_BYTES]],
    /// The field types of every variant of an enum.
    variant_fields: StoredTypeIdIter<'tables>,
}

impl ChildTypes<'_> {
    /// No child.
    const EMPTY: Self =
        Self { single: None, fields: &[], variant_fields: StoredTypeIds::EMPTY.iter() };
}

impl Iterator for ChildTypes<'_> {
    type Item = TypeId;

    // laws: unverified -- splits input byte slice prefix via core::slice::split_first
    fn next(&mut self) -> Option<TypeId> {
        if let Some(child) = self.single.take() {
            return Some(child);
        }
        if let Some((&wire, rest)) = self.fields.split_first() {
            self.fields = rest;
            return Some(TypeId::new(TypeChild::from_wire(wire).type_id));
        }
        self.variant_fields.next()
    }
}

/// Returns the fixed encoded size recorded in `summary`, or `None` when variable.
pub(crate) fn fixed_encoded_len_of(summary: &TypeSummary) -> Result<Option<usize>, FixedSizeError> {
    if Depth::ROOT.require(summary.fixed_depth).is_err() {
        return Err(FixedSizeError::NestingTooDeep);
    }
    match summary.fixed_state {
        SizeClass::Fixed | SizeClass::ZeroIndexed => Ok(Some(summary.fixed_len())),
        SizeClass::Variable => Ok(None),
        SizeClass::Overflow | SizeClass::Unvisited | SizeClass::Visiting => {
            Err(FixedSizeError::Malformed)
        }
    }
}

/// Returns whether `summary` encodes in zero bytes within the budget `depth`.
pub(crate) fn zero_sized_of(summary: &TypeSummary, depth: Depth) -> Result<bool, FixedSizeError> {
    match summary.fixed_state {
        SizeClass::Fixed | SizeClass::ZeroIndexed => {
            if summary.fixed_len() != 0 {
                return Ok(false);
            }
            if depth.require(summary.fixed_depth).is_err() {
                return Err(FixedSizeError::NestingTooDeep);
            }
            Ok(true)
        }
        SizeClass::Variable | SizeClass::Overflow => Ok(false),
        SizeClass::Unvisited | SizeClass::Visiting => Err(FixedSizeError::Malformed),
    }
}

/// Maps an unreadable summary to a failed size lookup.
const fn oversized(_: ViewError) -> FixedSizeError {
    FixedSizeError::Malformed
}

/// Returns the items of a collection definition: its bytes after the kind and the count.
fn collection_payload(definition: &[u8], count: u32) -> Result<&[u8], ViewError> {
    let prefix = compact::byte_len(u128::from(count)).saturating_add(1);
    let Some(payload) = definition.get(prefix..) else { return Err(ViewError::Malformed) };
    Ok(payload)
}

/// Returns the primitive a summary stores.
fn primitive(summary: &TypeSummary) -> Result<Primitive, QueryError> {
    let Ok(index) = u8::try_from(summary.data0) else { return Err(QueryError::Malformed) };
    Primitive::try_from_index(index).ok_or(QueryError::Malformed)
}
