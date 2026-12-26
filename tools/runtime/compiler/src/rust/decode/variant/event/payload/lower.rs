//! Resolves SCALE members against their frozen C fields.

extern crate alloc;

use alloc::collections::BTreeSet;

use metadata::depth::Depth;
use metadata::registry::wire::ViewError;
use metadata::registry::{Primitive, TypeDef, TypeId, TypeIds};

use crate::header::layout::{self, FieldType, Scalar};
use crate::names::{self, FieldName};
use crate::rust::decode::variant::event::borrowed::Borrowed;
use crate::rust::decode::variant::event::geometry::Extent;
use crate::rust::decode::variant::event::payload::{Encoding, Field, Inline, Lower, Payload, Tag};
use crate::rust::decode::variant::event::record::Record;
use crate::rust::decode::variant::event::tagged::{self, Tagged};
use crate::rust::decode::variant::event::tuple::Tuple;
use crate::rust::decode::variant::event::{self, text};
use crate::rust::decode::{self, variant};
use crate::rust::layout::Element;
use crate::rust::sequence::compact;
use crate::rust::{self, RenderError, naming};
use crate::{cast, growth};

impl Lower<'_, '_> {
    /// Resolves the C fields in metadata order, including their outer padding.
    pub(crate) fn fields(
        &self,
        fields: &[layout::Field],
        source: &metadata::registry::field::Fields<'_>,
        depth: Depth,
    ) -> Result<Option<Payload>, RenderError> {
        self.members(fields, source.len(), source.iter(), depth)
    }

    /// Resolves an ordered tuple against the positional members of its C declaration.
    pub(crate) fn tuple(
        &self,
        fields: &[layout::Field],
        items: &TypeIds<'_>,
        depth: Depth,
    ) -> Result<Option<Payload>, RenderError> {
        let members = items.iter().map(|item| {
            item.map(|ty| metadata::registry::field::Field { name: None, ty, type_name: None })
        });
        self.members(fields, items.len(), members, depth)
    }

    /// Lowers the members and the C padding between them.
    fn members<
        'metadata,
        I: Iterator<Item = Result<metadata::registry::field::Field<'metadata>, ViewError>>,
    >(
        &self,
        fields: &[layout::Field],
        count: u32,
        source: I,
        depth: Depth,
    ) -> Result<Option<Payload>, RenderError> {
        let count = cast::widen_u32_to_usize(count);
        if fields.is_empty() || fields.len() != count {
            return Ok(None);
        }
        let mut payload = Payload { fields: Vec::new(), size: Extent::ZERO, align: Extent::ONE };
        let mut seen = BTreeSet::new();
        // reason: the C alternative has one member for each source field in order.
        for (index, (field, member)) in fields.iter().zip(source).enumerate() {
            let member = member.map_err(|_fault| RenderError::Malformed)?;
            let name = format!("{}", FieldName::new(member.name, count, index));
            if field.name
                != names::c_field_identifier(name.as_bytes()).map_err(RenderError::Name)?
            {
                return Ok(None);
            }
            let Some(encoding) = self.encoding(field, member.ty, depth)? else { return Ok(None) };
            let (size, align) = encoding.layout(self.layouts)?;
            let offset = payload.size.round(align)?;
            let padding = offset.subtract(payload.size)?;
            let name = naming::field_name(name.as_bytes())?;
            if !seen.insert(name.clone()) {
                return Err(RenderError::ImportCollision);
            }
            let lowered = Field { name, encoding, padding };
            growth::push(&mut payload.fields, lowered, rust::MAX_ITEMS)
                .map_err(RenderError::Growth)?;
            payload.align = payload.align.max(align);
            payload.size = offset.add(size)?;
        }
        Ok(Some(payload))
    }

    /// Chooses an existing fixed reader or admits a C record composed of a single tag.
    fn encoding(
        &self,
        field: &layout::Field,
        id: TypeId,
        depth: Depth,
    ) -> Result<Option<Encoding>, RenderError> {
        let child = self.model.require(id).map_err(RenderError::Model)?;
        if field.array_len.is_some() || matches!(field.ty, FieldType::Fields(_)) {
            if let Some(items) = Inline::lower(self.model, field, &child.source.type_def)? {
                return Ok(Some(Encoding::Inline(items)));
            }
            if let TypeDef::Tuple(items) = child.source.type_def {
                return Ok(Tuple::lower(self, field, &items)?
                    .map(|tuple| Encoding::Tuple(Box::new(tuple))));
            }
            return Ok(None);
        }
        let element = match &field.ty {
            FieldType::Scalar(scalar) => {
                if let TypeDef::Array { len: 1, ty } = child.source.type_def
                    && *scalar == Scalar::U8
                    && self.model.require(ty).map_err(RenderError::Model)?.source.type_def
                        == TypeDef::Primitive(Primitive::U8)
                {
                    return Ok(Some(Encoding::Fixed(Element::Scalar(*scalar))));
                }
                if !matches!(child.source.type_def, TypeDef::Primitive(primitive) if Scalar::of(primitive) == Some(*scalar))
                {
                    return Ok(None);
                }
                Element::Scalar(*scalar)
            }
            FieldType::Named(name) => {
                let Some(index) = self.layouts.index(name) else {
                    return self.named(name, id, depth, &child.source.type_def);
                };
                Element::Layout(index)
            }
            FieldType::Fields(_)
            | FieldType::Pointer { target: _, many: _ }
            | FieldType::Size
            | FieldType::Slice
            | FieldType::UnionFields(_) => return Ok(None),
        };
        let (size, _) = self.layouts.element_layout(&element)?;
        let bytes = self.layouts.element_bytes(&element)?;
        if child.fixed_size != Some(bytes) {
            return Ok(None);
        }
        if size == bytes {
            return Ok(Some(Encoding::Fixed(element)));
        }
        if let Element::Layout(index) = element {
            return Ok(Some(Encoding::FixedPadded(index)));
        }
        Ok(None)
    }

    /// Chooses the reader that follows a named C view's SCALE representation.
    fn named(
        &self,
        name: &str,
        id: TypeId,
        depth: Depth,
        definition: &TypeDef<'_>,
    ) -> Result<Option<Encoding>, RenderError> {
        if let TypeDef::Compact(inner) = *definition
            && let Some(view) =
                self.view(name).filter(|view| view.type_id == Some(self.model.canonical_id(id)))
        {
            if let Some(wide) = Inline::compact(self.model, view, inner)? {
                return Ok(Some(Encoding::Inline(wide)));
            }
            return Ok(compact::lower_view(self.type_prefix, self.layouts, view)?
                .map(|compact| Encoding::CompactScalar(Box::new(compact))));
        }
        if let Some(cursor) = Borrowed::lower(self, name, id)? {
            return Ok(Some(Encoding::Borrowed(Box::new(cursor))));
        }
        if let Some(outputs) = self.sequence_outputs
            && let Some(cursor) = Borrowed::lower_event_records(self, outputs, name, id, depth)?
        {
            return Ok(Some(Encoding::Borrowed(Box::new(cursor))));
        }
        if let Some(index) = self.optional(name, id)? {
            return Ok(Some(Encoding::Optional(index)));
        }
        if let Some(tagged) = Tagged::lower(self, name, id, depth)? {
            return Ok(Some(Encoding::Tagged(Box::new(tagged))));
        }
        if let Some(record) = self.compact.decoded(id, name) {
            return Ok(Some(Encoding::Compact(Box::new(record.clone()))));
        }
        if let Some(record) = self.borrowed.bytes(id, name) {
            return Ok(Some(Encoding::BorrowedRecord(Box::new(record.clone()))));
        }
        if text::lower(self, name, id)? {
            return Ok(Some(Encoding::Text));
        }
        if let Some(record) = Record::lower(self, name, id, depth)? {
            return Ok(Some(Encoding::Record(Box::new(record))));
        }
        self.tag(name, id)
    }

    /// Resolves an option whose present payload is a fixed-size layout.
    fn optional(&self, name: &str, id: TypeId) -> Result<Option<usize>, RenderError> {
        decode::optional::fixed_payload(self.model, self.views, self.layouts, id, name)
    }

    /// Resolves the fieldless enum of a one-byte C tag record.
    fn tag(&self, name: &str, id: TypeId) -> Result<Option<Encoding>, RenderError> {
        let Some(carrier) = self.view(name) else { return Ok(None) };
        let [kind] = carrier.fields.as_slice() else { return Ok(None) };
        if carrier.type_id != Some(self.model.canonical_id(id)) || !event::is_tag(kind) {
            return Ok(None);
        }
        let source = tagged::source(self, id)?;
        let Some(variants) = variant::fieldless(self.model, id, &source)? else { return Ok(None) };
        let Some(path) = self.names.for_id(self.model, id) else { return Ok(None) };
        let tag = Tag { path: path.clone(), source: carrier.source.clone(), variants };
        Ok(Some(Encoding::Tag(Box::new(tag))))
    }
}
