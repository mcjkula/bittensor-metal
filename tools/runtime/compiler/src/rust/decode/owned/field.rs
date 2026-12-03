//! Layouts and emitted readers of the fields of an owned result.

use crate::rust::decode::owned::{Encoding, Field};
use crate::rust::decode::{self, optional, variant};
use crate::rust::import::Root;
use crate::rust::layout::{self, Element, Layouts};
use crate::rust::source::Source;
use crate::rust::{RenderError, export, structure};

/// The package whose fields are being written.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Representation {
    /// The Rust result in the interface package.
    Native,
    /// The C layout in the export package.
    Foreign,
    /// The C layout stored directly in an option union.
    ForeignCopy,
}

impl Representation {
    /// Whether this is the C representation.
    pub(crate) const fn is_foreign(self) -> bool {
        matches!(self, Self::Foreign | Self::ForeignCopy)
    }
}

/// Returns the padded size and alignment and records each computed C field offset.
pub(crate) fn layout(
    layouts: &Layouts,
    fields: &mut [Field],
) -> Result<(u32, u32, u32), RenderError> {
    let mut offset: u32 = 0;
    let mut align = 1;
    for field in fields {
        let (bytes, alignment) = match &field.encoding {
            Encoding::Fixed(element) => layouts.element_layout(element)?,
            Encoding::Compact(carrier) => layouts.element_layout(carrier.element())?,
            Encoding::CompactRecord(carrier) => (carrier.size, u64::BITS / u8::BITS),
            Encoding::Tag(_) => (1, 1),
            Encoding::Optional(element) => {
                let (size, alignment) = layouts.element_layout(element)?;
                (sum(size, alignment)?, alignment)
            }
        };
        let start = offset.checked_next_multiple_of(alignment).ok_or(RenderError::SizeOverflow)?;
        field.offset = start;
        field.padding = start.saturating_sub(offset);
        offset = sum(start, bytes)?;
        align = align.max(alignment);
    }
    let size = offset.checked_next_multiple_of(align).ok_or(RenderError::SizeOverflow)?;
    Ok((size, align, size.saturating_sub(offset)))
}

/// Adds the byte counts of two consecutive C regions.
fn sum(left: u32, right: u32) -> Result<u32, RenderError> {
    left.checked_add(right).ok_or(RenderError::SizeOverflow)
}

impl Encoding {
    /// Writes the field's type in the selected package.
    pub(crate) fn write_type(
        &self,
        writer: &mut Source,
        layouts: &Layouts,
        representation: Representation,
    ) -> Result<(), RenderError> {
        let foreign = representation.is_foreign();
        let root = if foreign { Root::Interface } else { Root::Local };
        match self {
            Self::Fixed(element) => write_element(writer, layouts, element, root),
            Self::Compact(carrier) if foreign => writer.name(carrier.reference(Root::Interface)),
            Self::Compact(carrier) => write_element(writer, layouts, carrier.element(), root),
            Self::CompactRecord(carrier) => {
                let path = if foreign { &carrier.foreign } else { &carrier.native };
                writer.name(path.reference(Root::Local))
            }
            Self::Tag(tag) if foreign && tag.reused => writer.text("u8"),
            Self::Tag(tag) => writer.name(tag.path.reference(root)),
            Self::Optional(element) if foreign => writer.name(optional::mirror(layouts, element)?),
            Self::Optional(element) => {
                writer.text("Option<")?;
                write_element(writer, layouts, element, root)?;
                writer.text(">")
            }
        }
    }

    /// Reads this field at the front of the unconsumed SCALE bytes.
    pub(crate) fn write_read(
        &self,
        writer: &mut Source,
        layouts: &Layouts,
    ) -> Result<(), RenderError> {
        match self {
            Self::Fixed(Element::Scalar(scalar)) => {
                decode::write_scalar(writer, Root::Local, *scalar)
            }
            Self::Fixed(Element::Layout(index)) => {
                writer.name(structure::reference(layouts, *index)?)?;
                writer.text("::decode")
            }
            Self::Compact(carrier) => {
                writer.name(carrier.reference(Root::Local))?;
                writer.text("::decode")
            }
            Self::CompactRecord(carrier) => {
                writer.name(carrier.native.reference(Root::Local))?;
                writer.text("::read")
            }
            Self::Tag(tag) => {
                writer.name(tag.path.reference(Root::Local))?;
                writer.text("::read")
            }
            Self::Optional(Element::Layout(index)) => {
                writer.name(optional::prefix(layouts, *index)?)
            }
            Self::Optional(Element::Scalar(scalar)) => {
                writer.name(optional::scalar_prefix(*scalar))
            }
        }
    }

    /// Writes the C field initializer from its native value.
    pub(crate) fn write_conversion(
        &self,
        writer: &mut Source,
        layouts: &Layouts,
        name: &str,
    ) -> Result<(), RenderError> {
        match self {
            Self::Tag(tag) if tag.reused => {
                variant::write_tag_number(
                    writer,
                    &tag.path.reference(Root::Interface),
                    &tag.variants,
                    &format!("value.{name}"),
                )?;
                writer.text(",\n")
            }
            Self::Fixed(_) | Self::Tag(_) => writer.line(format_args!("value.{name},\n")),
            Self::Compact(carrier) => {
                writer.name(carrier.reference(Root::Interface))?;
                writer.line(format_args!(" {{ value: value.{name} }},\n"))
            }
            Self::CompactRecord(_) | Self::Optional(_) => {
                self.write_type(writer, layouts, Representation::Foreign)?;
                writer.line(format_args!("::from(value.{name}),\n"))
            }
        }
    }
}

/// Writes the scalar or its fixed registry layout.
fn write_element(
    writer: &mut Source,
    layouts: &Layouts,
    element: &Element,
    root: Root,
) -> Result<(), RenderError> {
    match *element {
        Element::Scalar(scalar) => writer.text(layout::scalar_type(scalar)),
        Element::Layout(index) => {
            let fixed = structure::reference(layouts, index)?;
            writer.name(if root == Root::Interface { export::interface(fixed) } else { fixed })
        }
    }
}
