//! The C cursor type and the exports that advance each cursor.

use crate::rust::decode::variant::event::borrowed;
use crate::rust::import::{Reference, Root};
use crate::rust::layout::{self, Element, Layouts};
use crate::rust::sequence::borrowed::Borrowed;
use crate::rust::sequence::{self, Item, Sequence};
use crate::rust::source::{Package, Source};
use crate::rust::{Interface, RenderError, decode, export, structure};

mod text;

/// Writes the cursor support and each admitted sequence's next export.
pub fn write(package: &mut Package, interface: &Interface) -> Result<(), RenderError> {
    let sequences = &interface.sequences;
    let opens_view = interface.sequence_outputs.is_some();
    let optional_bytes = interface
        .sequence_outputs
        .as_ref()
        .is_some_and(sequence::output::Outputs::has_optional_bytes);
    if sequences.is_empty() && !opens_view {
        return Ok(());
    }
    let common = package.module(&[String::from(sequence::SEQUENCE)])?;
    common.doc = String::from("The C cursors of decoded sequences.");
    if sequences.is_empty() {
        common.items.text("use c::slice::Slice;\n\n")?;
    } else {
        common.items.text(text::ADVANCE_IMPORTS)?;
    }
    common.items.text(text::CURSOR)?;
    let opens_bytes = sequences.iter().any(|sequence| {
        matches!(sequence.item, Item::Borrowed(Borrowed::Bytes(_)) | Item::Variant(_))
    });
    let opens_payload = sequences.iter().any(|sequence| uses_projection(interface, sequence));
    if opens_view || opens_bytes || opens_payload {
        common.items.text(text::IMPL_START)?;
        if optional_bytes {
            common.items.text(text::INACTIVE)?;
        }
        common.items.text(text::START)?;
        if opens_payload {
            common.items.text(text::START_COUNTED)?;
        }
        if opens_bytes || optional_bytes {
            common.items.text(text::START_BYTES)?;
        }
        common.items.text("}\n\n")?;
    }
    if !sequences.is_empty() {
        common.items.text(&text::ADVANCE.replace("SOUNDNESS:", export::SAFETY_TAG))?;
    }
    for sequence in sequences {
        if let Item::Fixed(Element::Layout(index)) = sequence.item {
            decode::padding::write(package, &interface.layouts, index)?;
        }
        if let Item::Record(record) = &sequence.item {
            record.write_mirror(package, &interface.layouts)?;
        }
        if let Item::Tagged(tagged) = &sequence.item {
            tagged.write_mirror(package, &interface.layouts)?;
        }
        let path = [String::from(sequence::SEQUENCE), sequence.module.clone()];
        let module = package.module(&path)?;
        module.doc = format!("The C cursor of the sequence `{}`.", sequence.source);
        let _: bool = module.locals.insert(sequence.function.clone());
        if let Item::Variant(variant) = &sequence.item {
            sequence::variant::write(&mut module.items, variant)?;
        }
        if let Item::Nested(cursor) = &sequence.item {
            write_nested(&mut module.items, cursor)?;
        }
        if let Item::Uninhabited(storage) = &sequence.item {
            sequence::uninhabited::write(&mut module.items, *storage)?;
        }
        write_next(&mut module.items, &interface.layouts, sequence)?;
    }
    Ok(())
}

/// Reports whether an emitted projection uses this counted cursor.
fn uses_projection(interface: &Interface, sequence: &Sequence) -> bool {
    let used_by_result =
        interface.nested_results.iter().any(|result| result.borrows(&sequence.c_name))
            || interface.events.iter().any(|event| event.borrows(&sequence.c_name));
    used_by_result
        || interface.sequences.iter().any(|candidate| match &candidate.item {
            Item::Record(record) => record.borrows(&sequence.c_name),
            Item::Tagged(tagged) => tagged.borrows(&sequence.c_name),
            Item::Nested(cursor) => cursor.c_name() == sequence.c_name,
            Item::Fixed(_)
            | Item::Compact(_)
            | Item::Borrowed(_)
            | Item::Variant(_)
            | Item::Uninhabited(_)
            | Item::Owned(_) => false,
        })
}

/// Writes the next export of `sequence`.
fn write_next(
    writer: &mut Source,
    layouts: &Layouts,
    sequence: &Sequence,
) -> Result<(), RenderError> {
    let item = item_type(layouts, sequence)?;
    let mut reader = Source::EMPTY;
    let admission = if matches!(sequence.item, Item::Fixed(Element::Scalar(_))) {
        "unaligned"
    } else {
        "aligned"
    };
    reader.name(Reference::new(Root::CInterface, &["slice", admission]))?;
    reader.text(", ")?;
    match &sequence.item {
        Item::Fixed(Element::Layout(index)) if decode::padding::needed(layouts, *index)? => {
            reader.text("|input| ")?;
            reader.name(export::interface(structure::reference(layouts, *index)?))?;
            reader.text("::decode(input).map(|(item, rest)| (")?;
            reader.append(&item)?;
            reader.text("::from(item), rest))")?;
        }
        Item::Fixed(Element::Layout(_)) | Item::Compact(_) => {
            reader.append(&item)?;
            reader.text("::decode")?;
        }
        Item::Fixed(Element::Scalar(scalar)) => {
            decode::write_scalar(&mut reader, Root::Interface, *scalar)?
        }
        Item::Borrowed(borrowed) => write_borrowed(&mut reader, *borrowed)?,
        Item::Variant(_) | Item::Nested(_) => reader.text("read_item")?,
        Item::Owned(_) => {
            reader.text("|input| ")?;
            reader.name(Reference::new(
                Root::Interface,
                &[sequence::SEQUENCE, &sequence.module, "read_item"],
            ))?;
            reader.text("(input).map(|(value, rest)| (")?;
            reader.append(&item)?;
            reader.text("::from(value), rest))")?;
        }

        Item::Record(record) => {
            reader.text("|input| ")?;
            reader.name(record.native(Root::Interface))?;
            reader.text("::read(input).map(|(value, rest)| (")?;
            reader.append(&item)?;
            reader.text("::from(value), rest))")?;
        }
        Item::Tagged(tagged) => {
            reader.text("|input| ")?;
            reader.name(export::interface(tagged.reader()))?;
            reader.text("(input).map(|(value, rest)| (")?;
            reader.append(&item)?;
            reader.text("::from(value), rest))")?;
        }
        Item::Uninhabited(_) => reader.text("|_input| Err::<(_, &[u8]), ()>(())")?,
    }
    write_advance(
        writer,
        &sequence.c_name,
        &sequence.function,
        sequence.tag,
        sequence.length,
        &item,
        &reader,
    )
}

/// Names the admitted C sequence item.
fn item_type(layouts: &Layouts, sequence: &Sequence) -> Result<Source, RenderError> {
    let mut item = Source::EMPTY;
    match &sequence.item {
        Item::Fixed(Element::Scalar(scalar)) => item.text(layout::scalar_type(*scalar))?,
        Item::Fixed(Element::Layout(index)) => {
            let current = [String::from(sequence::SEQUENCE), sequence.module.clone()];
            decode::padding::write_name(&mut item, &current, layouts, *index)?;
        }
        Item::Compact(carrier) => item.name(carrier.reference(Root::Interface))?,
        Item::Borrowed(Borrowed::Bytes(tag)) => {
            item.name(Reference::new(Root::Local, &[sequence::SEQUENCE, "Cursor"]))?;
            item.line(format_args!("<{tag}>"))?;
        }
        Item::Borrowed(Borrowed::Text) => {
            item.name(Reference::new(Root::CInterface, &["slice", "Slice"]))?;
        }
        Item::Variant(_) => item.text("Variant")?,
        Item::Record(record) => item.name(record.mirror())?,
        Item::Tagged(tagged) => item.name(tagged.mirror())?,
        Item::Nested(cursor) => cursor.write_type(&mut item, Root::Interface)?,
        Item::Owned(record) => item.name(record.mirror())?,
        Item::Uninhabited(_) => item.text("ItemStorage")?,
    }
    Ok(item)
}

/// Reads the nested sequence and constructs its C cursor.
fn write_nested(writer: &mut Source, cursor: &borrowed::Borrowed) -> Result<(), RenderError> {
    writer.text("fn read_item(input: &[u8]) -> Result<(")?;
    cursor.write_type(writer, Root::Interface)?;
    writer.text(", &[u8]), ")?;
    writer.name(decode::error(Root::Interface))?;
    writer.text("> {\n    let (value, rest) = ")?;
    writer.name(cursor.native(Root::Interface))?;
    writer.text("::read_event(input)?;\n    Ok((")?;
    cursor.write_projection(writer, "value")?;
    writer.text(", rest))\n}\n\n")
}

/// Writes a frozen next export using the common sequence admission and commit.
pub(crate) fn write_advance(
    writer: &mut Source,
    c_name: &str,
    function: &str,
    tag: u32,
    length: Option<u32>,
    item: &Source,
    reader: &Source,
) -> Result<(), RenderError> {
    writer.doc("", "///", "The tag of the scale-info sequence type.")?;
    writer.line(format_args!("const TYPE_TAG: usize = {tag};\n\n"))?;
    let mut cursor = Source::EMPTY;
    cursor.name(Reference::new(Root::Local, &[sequence::SEQUENCE, "Cursor"]))?;
    cursor.text("<TYPE_TAG>")?;
    let mut flag = Source::EMPTY;
    flag.text("u8")?;
    writer.doc("", "///", &format!("Advances the sequence cursor `{c_name}` by one item.\n\n# Safety\n\nA non-null `cursor` is valid for a read and write of one initialized cursor. Its remaining bytes are valid for reads and stay unwritten throughout the call. Non-null output pointers are valid for writes of their pointees."))?;
    writer.line(format_args!(
        "#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {function}(cursor: "
    ))?;
    export::write_pointer(writer, &cursor)?;
    writer.text(", output_item: ")?;
    export::write_pointer(writer, item)?;
    writer.text(", output_has_item: ")?;
    export::write_pointer(writer, &flag)?;
    writer.text(") -> ")?;
    writer.name(export::status())?;
    writer.text(" {\n")?;
    export::write_safety(writer, &[" the caller guarantees the cursor and outputs for the call."])?;
    writer.text("    ")?;
    writer.name(Reference::new(Root::Local, &["status", "from_result"]))?;
    writer.text("(unsafe { advance_cursor(cursor, output_item, output_has_item) })\n}\n\n")?;
    writer.doc("", "///", "Admits the cursor and outputs, then decodes one item.\n\n# Safety\n\nThe caller guarantees the cursor and outputs as required by the C export.")?;
    writer.text("unsafe fn advance_cursor(cursor: ")?;
    export::write_pointer(writer, &cursor)?;
    writer.text(", output_item: ")?;
    export::write_pointer(writer, item)?;
    writer.text(", output_has_item: ")?;
    export::write_pointer(writer, &flag)?;
    writer.text(") -> Result<(), ")?;
    writer.name(export::status())?;
    writer.text("> {\n")?;
    export::write_safety(writer, &[" the caller guarantees the cursor and outputs for the call."])?;
    writer.text("    unsafe { ")?;
    writer.name(Reference::new(Root::Local, &[sequence::SEQUENCE, "advance"]))?;
    let length = match length {
        Some(length) => format!("Some({length})"),
        None => String::from("None"),
    };
    writer.line(format_args!("(cursor, output_item, output_has_item, {length}, "))?;
    writer.append(reader)?;
    writer.text(") }\n}\n")
}

/// Reads the item's prefix and builds its complete C carrier.
fn write_borrowed(writer: &mut Source, borrowed: Borrowed) -> Result<(), RenderError> {
    writer.text("|input| ")?;
    writer.name(borrowed.reader())?;
    writer.text("(input).map(|(bytes, rest)| (")?;
    match borrowed {
        Borrowed::Bytes(_) => {
            writer.name(Reference::new(Root::Local, &[sequence::SEQUENCE, "Cursor"]))?;
            writer.text("::start_bytes(bytes)")?;
        }
        Borrowed::Text => {
            writer.name(Reference::new(Root::CInterface, &["slice", "Slice"]))?;
            writer.text(" { ptr: bytes.as_ptr(), len: bytes.len() }")?;
        }
    }
    writer.text(", rest))")
}
