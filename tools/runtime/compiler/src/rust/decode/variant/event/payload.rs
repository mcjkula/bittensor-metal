//! Fixed fields of an event payload and the initialized bytes between them.

extern crate alloc;

use alloc::collections::BTreeMap;

use metadata::registry::{Primitive, TypeDef};

use crate::growth;
use crate::header::layout::{self, FieldType, Scalar, Struct};
use crate::model::Model;
use crate::rust::decode::variant::event::borrowed::Borrowed;
use crate::rust::decode::variant::event::geometry::Extent;
use crate::rust::decode::variant::event::record::Record;
use crate::rust::decode::variant::event::tagged::Tagged;
use crate::rust::decode::variant::event::text;
use crate::rust::decode::variant::event::tuple::Tuple;
use crate::rust::decode::variant::{self, Variant};
use crate::rust::dynamic::Composite;
use crate::rust::import::{Reference, Root};
use crate::rust::layout::{Element, Layouts};
use crate::rust::naming::{ItemPath, TypeNames};
use crate::rust::sequence::Sequence;
use crate::rust::sequence::compact::{self, Compact};
use crate::rust::sequence::output::Outputs;
use crate::rust::source::{Package, Source, Visibility};
use crate::rust::{self, RenderError, decode, export, package, structure};

mod lower;

/// Pointer alignment on 64-bit targets, which guarantees a borrowed reference carries a niche.
/// One field of the C payload and the prefix reader that supplies its value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Field {
    /// The C field name, also usable in Rust.
    name: String,
    /// The checked field encoding.
    encoding: Encoding,
    /// The bytes before this field that the C layout leaves unused.
    padding: Extent,
}

const _: () = assert!(size_of::<Field>() == 48, "the name, encoding and gap");

/// The types of SCALE values that can fill a fixed field.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Encoding {
    Fixed(Element),
    FixedPadded(usize),
    Tag(Box<Tag>),
    Borrowed(Box<Borrowed>),
    Optional(usize),
    Inline(Inline),
    Tuple(Box<Tuple>),
    Tagged(Box<Tagged>),
    Compact(Box<decode::record::Record>),
    CompactScalar(Box<Compact>),
    Record(Box<Record>),
    BorrowedRecord(Box<decode::borrowed::Record>),
    Text,
}

impl Encoding {
    /// Returns the size and alignment of the field on both C pointer widths.
    fn layout(&self, layouts: &Layouts) -> Result<(Extent, Extent), RenderError> {
        let (size, align) = match self {
            Self::Fixed(element) => layouts.element_layout(element)?,
            Self::FixedPadded(index) => layouts.element_layout(&Element::Layout(*index))?,
            Self::Tag(_) => (1, 1),
            Self::Inline(items) => items.layout(layouts)?,
            Self::Tuple(tuple) => return Ok(tuple.layout()),
            Self::Tagged(tagged) => return tagged.layout(),
            Self::Compact(record) => record.layout(layouts)?,
            Self::CompactScalar(compact) => layouts.element_layout(compact.element())?,
            Self::Record(record) => return record.layout(),
            Self::Borrowed(_) => return Ok((Extent::CURSOR, Extent::WORD)),
            Self::Text => return Ok((Extent::SLICE, Extent::WORD)),
            Self::BorrowedRecord(record) => {
                return Ok((Extent::CURSOR.repeat(record.cursor_count()?)?, Extent::WORD));
            }
            Self::Optional(index) => {
                let layout = layouts.get(*index)?;
                let size =
                    layout.size.checked_add(layout.align).ok_or(RenderError::SizeOverflow)?;
                (size, layout.align)
            }
        };
        Ok((Extent::same(size), Extent::same(align)))
    }

    /// Returns the native 64-bit Rust `(size, align)` of this field.
    fn native_layout(&self, layouts: &Layouts) -> Result<(u32, u32), RenderError> {
        match self {
            Self::Fixed(element) => layouts.element_layout(element),
            Self::FixedPadded(index) => layouts.element_layout(&Element::Layout(*index)),
            Self::Tag(_) => Ok((1, 1)),
            Self::Inline(items) => items.layout(layouts),
            Self::Tuple(tuple) => Ok((tuple.byte_len(), tuple.layout().1.bytes64)),
            Self::Tagged(tagged) => tagged.native_layout(layouts),
            Self::Compact(record) => record.layout(layouts),
            Self::CompactScalar(compact) => layouts.element_layout(compact.element()),
            Self::Record(record) => record.native_layout(layouts),
            Self::Borrowed(_) => Ok((24, 8)),
            Self::Text => Ok((16, 8)),
            Self::BorrowedRecord(record) => record.native_layout(),
            Self::Optional(index) => {
                let layout = layouts.get(*index)?;
                let size =
                    layout.size.checked_add(layout.align).ok_or(RenderError::SizeOverflow)?;
                Ok((size, layout.align))
            }
        }
    }

    /// Reports whether this field's native Rust type carries a non-null niche.
    fn has_niche(&self) -> bool {
        match self {
            Self::Borrowed(_) | Self::Text | Self::Tag(_) | Self::Optional(_) | Self::Tagged(_) => {
                true
            }
            Self::BorrowedRecord(record) => record.has_pointer_align(),
            Self::Record(record) => record.is_borrowed(),
            Self::Fixed(_)
            | Self::FixedPadded(_)
            | Self::Inline(_)
            | Self::Tuple(_)
            | Self::Compact(_)
            | Self::CompactScalar(_) => false,
        }
    }
}

/// Places contiguous fields at the zero offset of their nested C record.
pub(crate) fn group(mut fields: Vec<Field>, layouts: &Layouts) -> Result<Payload, RenderError> {
    fields.first_mut().ok_or(RenderError::Malformed)?.padding = Extent::ZERO;
    let mut payload = Payload { fields, size: Extent::ZERO, align: Extent::ONE };
    for field in &payload.fields {
        let (size, align) = field.encoding.layout(layouts)?;
        let start = payload.size.add(field.padding)?;
        if !start.is_aligned(align) {
            return Err(RenderError::Malformed);
        }
        payload.size = start.add(size)?;
        payload.align = payload.align.max(align);
    }
    Ok(payload)
}

/// Uses the verified C group at its offset in the enclosing record.
pub(crate) fn group_field(name: &str, padding: Extent, record: Record) -> Field {
    Field { name: String::from(name), encoding: Encoding::Record(Box::new(record)), padding }
}

/// An inline C array or contiguous homogeneous tuple.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Inline {
    scalar: Scalar,
    cardinality: u32,
    compact: bool,
}

impl Inline {
    /// Matches an inline array of bytes or the C record of a homogeneous integer pair.
    fn lower(
        model: &Model<'_>,
        field: &layout::Field,
        definition: &TypeDef<'_>,
    ) -> Result<Option<Self>, RenderError> {
        match (&field.ty, field.array_len, *definition) {
            (FieldType::Scalar(Scalar::U8), Some(width), TypeDef::Array { len, ty })
                if width == len =>
            {
                let item = model.require(ty).map_err(RenderError::Model)?;
                let byte = item.source.type_def == TypeDef::Primitive(Primitive::U8);
                Ok(if byte {
                    Some(Self { scalar: Scalar::U8, cardinality: len, compact: false })
                } else {
                    None
                })
            }
            (FieldType::Scalar(Scalar::U8), Some(16), TypeDef::Primitive(Primitive::U128)) => {
                Ok(Some(Self { scalar: Scalar::U8, cardinality: 16, compact: false }))
            }
            (FieldType::Fields(fields), None, TypeDef::Tuple(items)) => {
                Self::uniform_tuple(model, fields, &items)
            }
            _ => Ok(None),
        }
    }

    /// Matches the frozen C byte array holding a compact `u128`.
    fn compact(
        model: &Model<'_>,
        view: &Struct,
        inner: metadata::registry::TypeId,
    ) -> Result<Option<Self>, RenderError> {
        let [field] = view.fields.as_slice() else { return Ok(None) };
        if field.name != "value"
            || field.ty != FieldType::Scalar(Scalar::U8)
            || field.array_len != Some(16)
        {
            return Ok(None);
        }
        let inner = model.require(inner).map_err(RenderError::Model)?;
        if inner.source.type_def != TypeDef::Primitive(Primitive::U128) {
            return Ok(None);
        }
        Ok(Some(Self { scalar: Scalar::U8, cardinality: 16, compact: true }))
    }

    /// Admits an inline tuple of `N >= 2` matching primitive fields.
    fn uniform_tuple(
        model: &Model<'_>,
        fields: &[layout::Field],
        items: &metadata::registry::TypeIds<'_>,
    ) -> Result<Option<Self>, RenderError> {
        let Some(first) = fields.first() else { return Ok(None) };
        let Ok(count) = u32::try_from(fields.len()) else { return Ok(None) };
        if count < 2 || items.len() != count {
            return Ok(None);
        }
        let FieldType::Scalar(scalar) = first.ty else { return Ok(None) };
        if matches!(scalar, Scalar::Bool | Scalar::Char) {
            return Ok(None);
        }
        for (index, field) in fields.iter().enumerate() {
            if field.name != format!("field_{index}")
                || field.ty != first.ty
                || field.array_len.is_some()
            {
                return Ok(None);
            }
        }
        for item in items.iter() {
            let item = model
                .require(item.map_err(|_failure| RenderError::Malformed)?)
                .map_err(RenderError::Model)?;
            if !matches!(item.source.type_def, TypeDef::Primitive(primitive) if Scalar::of(primitive) == Some(scalar))
            {
                return Ok(None);
            }
        }
        Ok(Some(Self { scalar, cardinality: count, compact: false }))
    }

    /// Returns the C layout of the contiguous items.
    fn layout(self, layouts: &Layouts) -> Result<(u32, u32), RenderError> {
        let (width, alignment) = layouts.element_layout(&Element::Scalar(self.scalar))?;
        let size = width.checked_mul(self.cardinality).ok_or(RenderError::SizeOverflow)?;
        Ok((size, alignment))
    }

    /// Writes the corresponding native and C fixed array type.
    fn write_type(self, writer: &mut Source) -> Result<(), RenderError> {
        writer.line(format_args!(
            "[{}; {}]",
            rust::layout::scalar_type(self.scalar),
            self.cardinality
        ))
    }

    /// Reads exactly the declared number of elements.
    fn write_read(self, writer: &mut Source) -> Result<(), RenderError> {
        if self.compact {
            writer.name(Reference::new(Root::Scale, &["compact", "decode"]))?;
            writer.text("::<u128>(rest).map_err(")?;
            writer.name(decode::error(Root::Local))?;
            return writer.text("::Compact).map(|(value, rest)| (value.to_le_bytes(), rest))?;\n");
        }
        writer.name(Reference::new(Root::Local, &["fixed", "array"]))?;
        writer.text("(rest, ")?;
        decode::write_scalar(writer, Root::Local, self.scalar)?;
        writer.line(format_args!(", [0; {}])?;\n", self.cardinality))
    }
}

/// A one-byte fieldless enum used in a payload.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Tag {
    path: ItemPath,
    source: String,
    variants: Vec<Variant>,
}

const _: () = assert!(size_of::<Tag>() == 96, "the place, source and variants of a tag");

impl Tag {
    /// Names this tag from either generated package.
    fn reference(&self, root: Root) -> Reference {
        let mut path = self.path.module.clone();
        path.push(self.path.name.clone());
        Reference { root, path }
    }
}

impl Field {
    /// Returns the generated field name.
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    /// Returns the number of initialized bytes before the field in the C payload.
    pub(crate) const fn padding(&self) -> Extent {
        self.padding
    }

    /// Returns the C size and alignment of this field on both pointer widths.
    pub(crate) fn layout(&self, layouts: &Layouts) -> Result<(Extent, Extent), RenderError> {
        self.encoding.layout(layouts)
    }

    /// Writes the type of this field in the native or C package.
    pub(crate) fn write_type(
        &self,
        writer: &mut Source,
        layouts: &Layouts,
        root: Root,
    ) -> Result<(), RenderError> {
        match &self.encoding {
            Encoding::Fixed(Element::Scalar(scalar)) => {
                writer.text(rust::layout::scalar_type(*scalar))
            }
            Encoding::FixedPadded(index) if root == Root::Interface => {
                decode::padding::write_name(writer, &[], layouts, *index)
            }
            Encoding::Fixed(Element::Layout(index)) | Encoding::FixedPadded(index) => {
                let ty = structure::reference(layouts, *index)?;
                writer.name(if root == Root::Interface { export::interface(ty) } else { ty })
            }
            Encoding::Tag(tag) => writer.name(tag.reference(root)),
            Encoding::Inline(items) => items.write_type(writer),
            Encoding::Tuple(tuple) => tuple.write_type(writer, root),
            Encoding::Text if root == Root::Interface => writer.name(slice()),
            Encoding::Text => writer.text("&'input str"),
            Encoding::BorrowedRecord(record) if root == Root::Interface => {
                writer.name(record.mirror())
            }
            Encoding::BorrowedRecord(record) => {
                writer.name(record.native(root))?;
                writer.text("<'input>")
            }
            Encoding::Compact(record) if root == Root::Interface => writer.name(record.mirror()),
            Encoding::Compact(record) => writer.name(record.native(root)),
            Encoding::CompactScalar(compact) => writer.name(compact.reference(root)),
            Encoding::Record(record) if root == Root::Interface => writer.name(record.mirror()),
            Encoding::Record(record) => {
                writer.name(record.native(root))?;
                if record.is_borrowed() {
                    writer.text("<'input>")?;
                }
                Ok(())
            }
            Encoding::Tagged(tagged) if root == Root::Interface => writer.name(tagged.mirror()),
            Encoding::Tagged(tagged) => {
                writer.name(tagged.reference(root))?;
                if tagged.is_borrowed() {
                    writer.text("<'input>")?;
                }
                Ok(())
            }
            Encoding::Borrowed(cursor) => cursor.write_type(writer, root),
            Encoding::Optional(index) if root == Root::Interface => {
                writer.name(decode::optional::mirror(layouts, &Element::Layout(*index))?)
            }
            Encoding::Optional(index) => Self::write_optional(writer, layouts, root, *index),
        }
    }

    /// Writes the conversion from a decoded field to its C representation.
    pub(crate) fn write_conversion(
        &self,
        writer: &mut Source,
        layouts: &Layouts,
    ) -> Result<(), RenderError> {
        let name = self.name();
        match &self.encoding {
            Encoding::Borrowed(cursor) => cursor.write_value(writer, name),
            Encoding::Tagged(tagged) => self.write_mirrored(writer, tagged.mirror(), ""),
            Encoding::Compact(record) => self.write_mirrored(writer, record.mirror(), ""),
            Encoding::Record(record) => self.write_mirrored(writer, record.mirror(), ""),
            Encoding::BorrowedRecord(record) => self.write_mirrored(writer, record.mirror(), "&"),
            Encoding::Text => {
                writer.line(format_args!("{name}: "))?;
                writer.name(slice())?;
                writer.line(format_args!(" {{ ptr: {name}.as_ptr(), len: {name}.len() }}, "))
            }
            Encoding::Optional(index) => {
                writer.line(format_args!("{name}: "))?;
                writer.name(decode::optional::mirror(layouts, &Element::Layout(*index))?)?;
                writer.line(format_args!("::from({name}), "))
            }
            Encoding::FixedPadded(index) => {
                writer.line(format_args!("{name}: "))?;
                decode::padding::write_name(writer, &[], layouts, *index)?;
                writer.line(format_args!("::from({name}), "))
            }
            Encoding::Fixed(_)
            | Encoding::Tag(_)
            | Encoding::Inline(_)
            | Encoding::Tuple(_)
            | Encoding::CompactScalar(_) => writer.line(format_args!("{name}, ")),
        }
    }

    /// Writes the field's SCALE prefix reader against the remaining input.
    pub(crate) fn write_read(
        &self,
        writer: &mut Source,
        layouts: &Layouts,
        indent: &str,
    ) -> Result<(), RenderError> {
        let binding = decode::payload_binding(&self.name);
        if binding.len() == 1 {
            variant::event::distinct::write_field_expectation(writer, indent)?;
        }
        writer.line(format_args!("{indent}let ({binding}, rest) = "))?;
        match &self.encoding {
            Encoding::Fixed(Element::Scalar(scalar)) => {
                decode::write_scalar(writer, Root::Local, *scalar)?
            }
            Encoding::Fixed(Element::Layout(index)) | Encoding::FixedPadded(index) => {
                writer.name(structure::reference(layouts, *index)?)?;
                writer.text("::decode")?;
            }
            Encoding::Tag(tag) => {
                writer.name(tag.reference(Root::Local))?;
                writer.text("::read")?;
            }
            Encoding::Borrowed(cursor) => return cursor.write_read(writer),
            Encoding::Optional(index) => writer.name(decode::optional::prefix(layouts, *index)?)?,
            Encoding::Tagged(tagged) => writer.name(tagged.reader())?,
            Encoding::Text => writer.name(Reference::new(Root::Local, &["fixed", "text"]))?,
            Encoding::Compact(record) => {
                writer.name(record.native(Root::Local))?;
                writer.text("::read")?;
            }
            Encoding::CompactScalar(compact) => {
                writer.name(compact.reference(Root::Local))?;
                writer.text("::decode")?;
            }
            Encoding::BorrowedRecord(record) => {
                writer.name(record.native(Root::Local))?;
                writer.text("::read_prefix(rest).map_err(")?;
                writer.name(Reference::new(Root::Local, &["fixed", "sequence_error"]))?;
                return writer.text(")?;\n");
            }
            Encoding::Record(record) => {
                writer.name(record.native(Root::Local))?;
                writer.text("::read")?;
            }
            Encoding::Inline(items) => return items.write_read(writer),
            Encoding::Tuple(tuple) => {
                tuple.write_type(writer, Root::Local)?;
                writer.text("::read")?;
            }
        }
        writer.text("(rest)?;\n")
    }

    /// Reports whether the field holds borrowed input.
    fn is_borrowed(&self) -> bool {
        match &self.encoding {
            Encoding::Borrowed(_) | Encoding::BorrowedRecord(_) | Encoding::Text => true,
            Encoding::Tagged(tagged) => tagged.is_borrowed(),
            Encoding::Record(record) => record.is_borrowed(),
            Encoding::Fixed(_)
            | Encoding::FixedPadded(_)
            | Encoding::Tag(_)
            | Encoding::Inline(_)
            | Encoding::Tuple(_)
            | Encoding::Optional(_)
            | Encoding::Compact(_)
            | Encoding::CompactScalar(_) => false,
        }
    }

    /// Returns the layout whose reader this field uses, if it has one.
    fn layouts(&self, output: &mut Vec<usize>) -> Result<(), RenderError> {
        match &self.encoding {
            Encoding::Fixed(Element::Layout(index))
            | Encoding::FixedPadded(index)
            | Encoding::Optional(index) => {
                growth::push(output, *index, rust::MAX_ITEMS).map_err(RenderError::Growth)
            }
            Encoding::CompactScalar(compact) => match compact.element() {
                Element::Layout(index) => {
                    growth::push(output, *index, rust::MAX_ITEMS).map_err(RenderError::Growth)
                }
                Element::Scalar(_) => Ok(()),
            },
            Encoding::Tagged(tagged) => tagged.layouts(output),
            Encoding::Tuple(tuple) => tuple.layouts(output),
            Encoding::Record(record) => record.layouts(output),
            Encoding::Fixed(Element::Scalar(_))
            | Encoding::Tag(_)
            | Encoding::Borrowed(_)
            | Encoding::Inline(_)
            | Encoding::Compact(_)
            | Encoding::BorrowedRecord(_)
            | Encoding::Text => Ok(()),
        }
    }

    /// Writes the decoded value of an optional fixed layout.
    fn write_optional(
        writer: &mut Source,
        layouts: &Layouts,
        root: Root,
        index: usize,
    ) -> Result<(), RenderError> {
        let reference = structure::reference(layouts, index)?;
        writer.text("Option<")?;
        writer.name(if root == Root::Interface {
            export::interface(reference)
        } else {
            reference
        })?;
        writer.text(">")
    }

    /// Writes a field converted through its existing C mirror.
    fn write_mirrored(
        &self,
        writer: &mut Source,
        mirror: Reference,
        prefix: &str,
    ) -> Result<(), RenderError> {
        let name = self.name();
        writer.line(format_args!("{name}: "))?;
        writer.name(mirror)?;
        writer.line(format_args!("::from({prefix}{name}), "))
    }
}

/// The fields and layout of one alternative of an event union.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Payload {
    /// The fields in SCALE order.
    pub fields: Vec<Field>,
    /// The bytes through the final field, before rounding to `align`.
    pub size: Extent,
    /// The alignment of the widest field.
    pub align: Extent,
}

const _: () = assert!(size_of::<Payload>() == 40, "the fields, size and alignment");

impl Payload {
    /// Reports whether this record can use the native layout as its C output.
    pub(crate) fn is_padding_free(&self) -> bool {
        !self.is_borrowed()
            && self.size.is_aligned(self.align)
            && self.fields.iter().all(|field| {
                field.padding.is_zero()
                    && !matches!(
                        field.encoding,
                        Encoding::Optional(_)
                            | Encoding::FixedPadded(_)
                            | Encoding::Tagged(_)
                            | Encoding::Compact(_)
                            | Encoding::CompactScalar(_)
                            | Encoding::Record(_)
                    )
            })
    }

    /// Reports whether a field borrows the encoded input.
    pub(crate) fn is_borrowed(&self) -> bool {
        self.fields.iter().any(Field::is_borrowed)
    }

    /// Adds the layouts needed by this payload's readers.
    pub(crate) fn layouts(&self, output: &mut Vec<usize>) -> Result<(), RenderError> {
        for field in &self.fields {
            field.layouts(output)?;
        }
        Ok(())
    }

    /// Reports whether this decoded record exceeds the by-value budget.
    pub(crate) fn passed_by_reference(&self) -> Result<bool, RenderError> {
        Ok(self.size.round(self.align)?.bytes64 > structure::BY_VALUE_BYTES)
    }

    /// Returns the native 64-bit Rust `(size, align)` of this payload's fields.
    pub(crate) fn native_layout(&self, layouts: &Layouts) -> Result<(u32, u32), RenderError> {
        let mut fields = Vec::with_capacity(self.fields.len());
        for field in &self.fields {
            fields.push(field.encoding.native_layout(layouts)?);
        }
        fields.sort_unstable_by_key(|&(_, field_align)| core::cmp::Reverse(field_align));
        let mut size: u32 = 0;
        let mut align: u32 = 1;
        for (field_size, field_align) in fields {
            size = size
                .checked_next_multiple_of(field_align)
                .and_then(|aligned| aligned.checked_add(field_size))
                .ok_or(RenderError::SizeOverflow)?;
            align = align.max(field_align);
        }
        let padded = size.checked_next_multiple_of(align).ok_or(RenderError::SizeOverflow)?;
        Ok((padded, align))
    }

    /// Reports whether any field carries a non-null niche.
    pub(crate) fn has_niche(&self) -> bool {
        self.fields.iter().any(|field| field.encoding.has_niche())
    }

    /// Reports whether every native field implements equality.
    pub(crate) fn supports_equality(&self) -> bool {
        self.fields.iter().all(|field| match &field.encoding {
            Encoding::Tagged(tagged) => tagged.supports_equality(),
            Encoding::Compact(_)
            | Encoding::Record(_)
            | Encoding::Borrowed(_)
            | Encoding::BorrowedRecord(_) => false,
            Encoding::Fixed(_)
            | Encoding::FixedPadded(_)
            | Encoding::Tag(_)
            | Encoding::Optional(_)
            | Encoding::Inline(_)
            | Encoding::Tuple(_)
            | Encoding::Text
            | Encoding::CompactScalar(_) => true,
        })
    }

    /// Reports whether the payload uses the named C cursor.
    pub(crate) fn borrows(&self, name: &str) -> bool {
        self.fields.iter().any(|field| match &field.encoding {
            Encoding::Borrowed(cursor) => cursor.c_name() == name,
            Encoding::Tagged(tagged) => tagged.borrows(name),
            Encoding::Record(record) => record.borrows(name),
            Encoding::Fixed(_)
            | Encoding::FixedPadded(_)
            | Encoding::Tag(_)
            | Encoding::Inline(_)
            | Encoding::Tuple(_)
            | Encoding::Optional(_)
            | Encoding::Compact(_)
            | Encoding::BorrowedRecord(_)
            | Encoding::Text
            | Encoding::CompactScalar(_) => false,
        })
    }

    /// Emits each checked tag used by this payload in its scale-info module.
    pub(crate) fn write_interface(
        &self,
        package: &mut Package,
        layouts: &Layouts,
    ) -> Result<(), RenderError> {
        for field in &self.fields {
            if let Encoding::Optional(index) = field.encoding {
                decode::optional::write_prefix(package, layouts, index)?;
            }
            if let Encoding::Tagged(tagged) = &field.encoding {
                tagged.write_interface(package, layouts, Visibility::Private)?;
            }
            match &field.encoding {
                Encoding::Record(record) => {
                    record.write_interface(package, layouts, Visibility::Private)?;
                }
                Encoding::Tuple(tuple) => tuple.write_interface(package, layouts)?,
                Encoding::Borrowed(cursor) => cursor.write_interface(package)?,
                Encoding::BorrowedRecord(_) => text::write_sequence_error(package)?,
                Encoding::Text => text::write_reader(package)?,
                Encoding::CompactScalar(carrier) => compact::write(package, layouts, carrier)?,
                Encoding::Fixed(_)
                | Encoding::FixedPadded(_)
                | Encoding::Tag(_)
                | Encoding::Inline(_)
                | Encoding::Optional(_)
                | Encoding::Compact(_)
                | Encoding::Tagged(_) => {}
            }
            let Encoding::Tag(tag) = &field.encoding else { continue };
            package::registry_docs(package, &tag.path.module, &format!("`{}`", tag.source))?;
            let module = package.module(&tag.path.module)?;
            if module.locals.insert(tag.path.name.clone()) {
                let doc = format!("The SCALE variants of `{}`.", tag.source);
                variant::write_kind(
                    &mut module.items,
                    &tag.path.name,
                    &tag.source,
                    &doc,
                    &tag.variants,
                )?;
            }
        }
        Ok(())
    }

    /// Emits the C mirrors used by the payload fields.
    pub(crate) fn write_mirrors(
        &self,
        package: &mut Package,
        layouts: &Layouts,
    ) -> Result<(), RenderError> {
        for field in &self.fields {
            if let Encoding::FixedPadded(index) = field.encoding {
                decode::padding::write(package, layouts, index)?;
            }
            if let Encoding::Optional(index) = field.encoding {
                decode::optional::write_mirror(package, layouts, &Element::Layout(index))?;
            }
            if let Encoding::Tagged(tagged) = &field.encoding {
                tagged.write_mirror(package, layouts)?;
            }
            if let Encoding::Record(record) = &field.encoding {
                record.write_mirror(package, layouts)?;
            }
        }
        Ok(())
    }
}

/// The metadata and frozen C declarations used to resolve each payload.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Lower<'source, 'metadata> {
    /// The variants and types reachable from each operation.
    pub model: &'source Model<'metadata>,
    /// The frozen declarations of dynamic C outputs.
    pub views: &'source [Struct],
    /// The dynamic C outputs indexed by C typedef name.
    pub views_by_name: &'source BTreeMap<&'source str, &'source Struct>,
    /// The named fixed field readers.
    pub layouts: &'source Layouts,
    /// The generated names of scale-info types.
    pub names: &'source TypeNames,
    /// Native composites that encode an input.
    pub inputs: &'source [Composite],
    /// The sequences with admitted item decoders.
    pub sequences: &'source [Sequence],
    /// The prefix shared by C types of the admitted runtime.
    pub type_prefix: &'source str,
    /// Compact records with an existing native reader and C mirror.
    pub compact: &'source decode::record::Records,
    /// Already admitted borrowed byte records with C projections.
    pub borrowed: &'source decode::borrowed::Records,
    /// Registries already emitted for sequence outputs.
    pub sequence_outputs: Option<&'source Outputs>,
}

impl<'source, 'metadata> Lower<'source, 'metadata> {
    /// Looks up a dynamic C view declaration by its C typedef name.
    pub(crate) fn view(&self, name: &str) -> Option<&'source Struct> {
        self.views_by_name.get(name).copied()
    }

    /// Resolves borrowed fields against the cursors admitted so far.
    pub(crate) const fn with_sequences<'next>(
        &'next self,
        sequences: &'next [Sequence],
    ) -> Lower<'next, 'metadata> {
        let mut lower = *self;
        lower.sequences = sequences;
        lower
    }
}

/// Names the frozen pointer and extent carrier.
fn slice() -> Reference {
    Reference::new(Root::CInterface, &["slice", "Slice"])
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn oversized_test_payload(cardinality: u32) -> Payload {
        Payload {
            fields: vec![
                Field {
                    name: String::from("wide"),
                    encoding: Encoding::Inline(Inline {
                        scalar: Scalar::U8,
                        cardinality,
                        compact: false,
                    }),
                    padding: Extent::ZERO,
                },
                Field {
                    name: String::from("aligned"),
                    encoding: Encoding::Fixed(Element::Scalar(Scalar::U64)),
                    padding: Extent::ZERO,
                },
            ],
            size: Extent::ZERO,
            align: Extent::ONE,
        }
    }

    #[test]
    fn native_layout_returns_size_overflow_instead_of_panicking() {
        let payload = oversized_test_payload(u32::MAX - 1);
        assert_eq!(payload.native_layout(&Layouts::EMPTY), Err(RenderError::SizeOverflow));
    }
}
