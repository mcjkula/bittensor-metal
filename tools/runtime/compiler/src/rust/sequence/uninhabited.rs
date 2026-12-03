//! C pointer admission for a sequence whose item type has no values.

use crate::header::Target;
use crate::header::layout::View;
use crate::rust::layout::Layouts;
use crate::rust::layout::abi::Declarations;
use crate::rust::sequence::Item;
use crate::rust::source::Source;
use crate::rust::{RenderError, dynamic};

/// The extent and alignment of an item whose type has no value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Storage {
    /// The size of the original C item on the two word widths.
    bytes: [u32; 2],
    /// Its common C alignment.
    alignment: u32,
}

/// Retains the output extent even though no item can be published.
pub(crate) fn lower(
    target: &Target<'_>,
    layouts: &Layouts,
    cursor: &View,
) -> Result<Option<Item>, RenderError> {
    let Some(name) = &cursor.item_value_type else { return Ok(None) };
    let declarations = Declarations { target, fixed: layouts };
    let narrow = declarations.declaration(name, dynamic::NARROW_POINTER)?;
    let wide = declarations.declaration(name, dynamic::WIDE_POINTER)?;
    if narrow.align != wide.align {
        return Ok(None);
    }
    let bytes = [narrow.bytes, wide.bytes];
    Ok(Some(Item::Uninhabited(Storage { bytes, alignment: wide.align })))
}

/// Names the complete layout of the unwritten C item destination.
pub(crate) fn write(writer: &mut Source, storage: Storage) -> Result<(), RenderError> {
    let [narrow, wide] = storage.bytes;
    writer.line(format_args!(
        "/// The frozen C storage of an uninhabited item.\n\
         #[derive(Debug, Clone, Copy)]\n#[repr(C, align({}))]\npub struct ItemStorage(\n\
         /// The bytes of one C item.\npub ",
        storage.alignment
    ))?;
    let extent = if narrow == wide {
        format!("{narrow}")
    } else {
        format!(
            "if size_of::<usize>() == {} {{ {narrow} }} else {{ {wide} }}",
            dynamic::NARROW_POINTER
        )
    };
    writer.line(format_args!("[u8; {extent}]"))?;
    writer.text(");\n\n")?;
    writer.line(format_args!(
        "const _: () = assert!(size_of::<ItemStorage>() == ({extent}) && align_of::<ItemStorage>() == {}, \"the frozen C item extent and alignment\");\n\n",
        storage.alignment
    ))
}
