//! Borrowed Rust cursors for sequences with admitted items.

use crate::rust::decode::variant::event;
use crate::rust::import::{Reference, Root};
use crate::rust::layout::{self, Element, Layouts};
use crate::rust::sequence::borrowed::Borrowed;
use crate::rust::sequence::{self, Item, Sequence, compact, output};
use crate::rust::source::{Package, Source};
use crate::rust::{Interface, RenderError, decode, structure};

mod text;

/// Writes the typed cursor for each sequence.
pub fn write(package: &mut Package, interface: &Interface) -> Result<(), RenderError> {
    if let Some(outputs) = &interface.sequence_outputs {
        output::emit::write_interface(package, outputs)?;
    }
    let layouts = &interface.layouts;
    let sequences = &interface.sequences;
    let typed = interface.sequence_outputs.as_ref().is_some_and(output::Outputs::has_items);
    if sequences.is_empty() && !typed {
        return Ok(());
    }
    let shared = package.module(&[String::from(sequence::SEQUENCE)])?;
    shared.doc = String::from("Borrowed cursors and readers of encoded sequences.");
    if !sequences.is_empty() {
        shared.items.text(text::SEQUENCE)?;
    }
    shared.items.text(text::SKIP_ITEMS)?;
    for sequence in sequences {
        if let Item::Compact(carrier) = &sequence.item {
            compact::write(package, layouts, carrier)?;
        }
        let path = [String::from(sequence::SEQUENCE), sequence.module.clone()];
        let topics = interface
            .event_cursors
            .as_ref()
            .is_some_and(|cursors| cursors.borrows(&sequence.c_name));
        let event = topics || interface.events.iter().any(|event| event.borrows(&sequence.c_name));
        let nested = interface.nested_results.iter().any(|result| result.borrows(&sequence.c_name));
        let composite = sequences.iter().any(|candidate| {
            matches!(&candidate.item, Item::Record(record) if record.borrows(&sequence.c_name))
                || matches!(&candidate.item, Item::Tagged(tagged) if tagged.borrows(&sequence.c_name))
        });
        let external_reader = topics || sequences.iter().any(|candidate| {
            matches!(&candidate.item, Item::Nested(cursor) if cursor.c_name() == sequence.c_name)
        });
        let contained = composite || nested;
        let payload = event || contained || external_reader;
        if payload && matches!(sequence.item, Item::Borrowed(_) | Item::Variant(_)) {
            event::text::write_sequence_error(package)?;
        }
        let module = package.module(&path)?;
        module.doc = format!("The decoded sequence `{}`.", sequence.source);
        let _: bool = module.locals.insert(String::from("Cursor"));
        if let Item::Owned(record) = &sequence.item {
            write_owned_reader(&mut module.items, record)?;
        }
        let record = interface.borrowed_records.uses_cursor(&sequence.module);
        let readers = CursorReaders { payload, record, external_reader };
        write_cursor(&mut module.items, layouts, sequence, &path, readers)?;
        module.items.text("}\n")?;
    }
    Ok(())
}

/// Shares the existing owned prefix reader with the C sequence item export.
fn write_owned_reader(
    writer: &mut Source,
    record: &sequence::OwnedItem,
) -> Result<(), RenderError> {
    writer.doc("", "///", "Reads the owned item at the front of a SCALE sequence.")?;
    writer.text("pub fn read_item(input: &[u8]) -> Result<(")?;
    writer.name(record.native())?;
    writer.text(", &[u8]), ")?;
    writer.name(decode::error(Root::Local))?;
    writer.text("> {\n    ")?;
    writer.name(record.native())?;
    writer.text("::read(input)\n}\n\n")
}

/// Exposes the validated cursor contents to an event's C conversion.
fn write_event_reader(
    writer: &mut Source,
    item: &Item,
    visibility: &str,
) -> Result<(), RenderError> {
    writer.text("\n")?;
    writer.doc("    ", "///", "Reads the counted sequence at the front of the event field.")?;
    writer.line(format_args!(
        "    {visibility}fn read_event(input: &'input [u8]) -> Result<(Self, &'input [u8]), "
    ))?;
    writer.name(decode::error(Root::Local))?;
    writer.text("> {\n        Self::read_prefix(input).map_err(|failure| match failure {\n")?;
    let failure = Reference::new(Root::Local, &[sequence::SEQUENCE, "DecodeError"]);
    writer.text("            ")?;
    writer.name(failure.clone())?;
    writer.text("::Length(error) => ")?;
    writer.name(decode::error(Root::Local))?;
    writer.text("::Compact(error),\n            ")?;
    writer.name(failure.clone())?;
    writer.text("::Item(error) => ")?;
    write_item_error(writer, item)?;
    writer.text(",\n            ")?;
    writer.name(failure)?;
    writer.text("::UnexpectedTrailingBytes => ")?;
    writer.name(decode::error(Root::Local))?;
    writer.text("::UnexpectedTrailingBytes,\n        })\n    }\n")
}

/// Converts the admitted sequence item's own error to the containing record's error.
fn write_item_error(writer: &mut Source, item: &Item) -> Result<(), RenderError> {
    let convert_bytes = Reference::new(Root::Local, &["fixed", "sequence_error"]);
    match item {
        Item::Borrowed(Borrowed::Bytes(_)) => {
            writer.name(convert_bytes)?;
            writer.text("(error)")
        }
        Item::Variant(_) => {
            let error =
                Reference::new(Root::Local, &[sequence::SEQUENCE, "output", "SequenceError"]);
            let common = decode::error(Root::Local);
            writer.text("match error {\n                ")?;
            writer.name(error.clone())?;
            writer.text("::Length(error) => ")?;
            writer.name(common.clone())?;
            writer.text("::Compact(error),\n                ")?;
            writer.name(error.clone())?;
            writer.text("::Value(error) => ")?;
            writer.name(common.clone())?;
            writer.text("::Metadata(error),\n                ")?;
            writer.name(error.clone())?;
            writer.text("::Bytes(error) => ")?;
            writer.name(convert_bytes)?;
            writer.text("(error),\n                ")?;
            writer.name(error.clone())?;
            writer.text("::UnexpectedTrailingBytes => ")?;
            writer.name(common)?;
            writer.text("::UnexpectedTrailingBytes,\n                ")?;
            writer.name(error)?;
            writer.text("::Item(error) => error,\n            }")
        }
        Item::Fixed(_)
        | Item::Compact(_)
        | Item::Record(_)
        | Item::Tagged(_)
        | Item::Nested(_)
        | Item::Owned(_) => writer.text("error"),
        Item::Borrowed(Borrowed::Text) | Item::Uninhabited(_) => Err(RenderError::Malformed),
    }
}

/// Exposes the existing counted fixed-item reader to a containing record.
fn write_prefix_reader(
    writer: &mut Source,
    layouts: &Layouts,
    sequence: &Sequence,
    current: &[String],
) -> Result<(), RenderError> {
    writer.text("\n")?;
    writer.doc("    ", "///", "Reads the complete sequence at the front of this record.")?;
    writer.text(
        "    pub(crate) fn read_prefix(input: &'input [u8]) -> Result<(Self, &'input [u8]), ",
    )?;
    writer.name(Reference::new(Root::Local, &[sequence::SEQUENCE, "DecodeError"]))?;
    writer.text("<")?;
    let (_, read, error) = item_reader(layouts, sequence, current)?;
    writer.name(error)?;
    writer.text(">> {\n        let (items, rest) = ")?;
    writer.name(Reference::new(Root::Local, &[sequence::SEQUENCE, "Sequence"]))?;
    let length = match sequence.length {
        Some(length) => format!("Some({length})"),
        None => String::from("None"),
    };
    writer.line(format_args!("::read(input, {length}, "))?;
    writer.append(&read)?;
    writer.text(")?;\n        Ok((Self { items }, rest))\n    }\n")
}

/// Which extra reader methods a sequence cursor exposes for containing decoders.
#[derive(Clone, Copy)]
struct CursorReaders {
    /// Whether an event, result, or composite payload embeds this cursor.
    payload: bool,
    /// Whether a borrowed record decodes this cursor inline.
    record: bool,
    /// Whether another crate or outer event cursor calls `read_event`.
    external_reader: bool,
}

/// Writes the cursor and its typed reader in `STRUCT-6` order.
fn write_cursor(
    writer: &mut Source,
    layouts: &Layouts,
    sequence: &Sequence,
    current: &[String],
    readers: CursorReaders,
) -> Result<(), RenderError> {
    let CursorReaders { payload, record, external_reader } = readers;
    let state = Reference::new(Root::Local, &[sequence::SEQUENCE, "Sequence"]);
    let failure = Reference::new(Root::Local, &[sequence::SEQUENCE, "DecodeError"]);
    let (item, read, error) = item_reader(layouts, sequence, current)?;
    writer.doc("", "///", &format!("A cursor over the decoded sequence `{}`.", sequence.source))?;
    writer.text("#[derive(Debug, Clone, Copy)]\npub struct Cursor<'input> {\n")?;
    writer.doc("    ", "///", "The unread items.")?;
    writer.text("    items: ")?;
    writer.name(state.clone())?;
    writer.text("<'input>,\n}\n\nimpl<'input> Cursor<'input> {\n")?;
    writer.doc(
        "    ",
        "///",
        "Validates the entire encoded sequence and opens a cursor over its items.",
    )?;
    writer.text("    pub fn decode(input: &'input [u8]) -> Result<Self, ")?;
    writer.name(failure)?;
    writer.text("<")?;
    writer.name(error.clone())?;
    writer.text(">> {\n        let items = ")?;
    writer.name(state)?;
    let length = match sequence.length {
        Some(length) => format!("Some({length})"),
        None => String::from("None"),
    };
    writer.line(format_args!("::decode(input, {length}, "))?;
    writer.append(&read)?;
    writer.text(")?;\n        Ok(Self { items })\n    }\n")?;
    if payload || record {
        write_prefix_reader(writer, layouts, sequence, current)?;
    }
    if payload {
        write_event_reader(
            writer,
            &sequence.item,
            if external_reader { "pub " } else { "pub(crate) " },
        )?;
    }
    if payload || record {
        writer.text("\n")?;
        writer.doc("    ", "///", "Returns the unread item count and its complete SCALE bytes.")?;
        writer.text("    pub const fn remaining(&self) -> (usize, &'input [u8]) {\n        (self.items.count, self.items.remaining)\n    }\n")?;
    }
    writer.text("\n")?;
    writer.doc("    ", "///", "Returns the next item, or `None` at the end of the sequence.")?;
    writer.text("    pub fn next_item(&mut self) -> Result<Option<")?;
    writer.append(&item)?;
    writer.text(">, ")?;
    writer.name(error)?;
    writer.text("> {\n        self.items.next_item(")?;
    writer.append(&read)?;
    writer.text(")\n    }\n")
}

/// Names the error of the item's prefix decoder.
fn item_failure(item: &Item) -> Reference {
    match item {
        Item::Borrowed(borrowed) => borrowed.error(),
        Item::Variant(_) => {
            Reference::new(Root::Local, &[sequence::SEQUENCE, "output", "SequenceError"])
        }
        Item::Fixed(_)
        | Item::Compact(_)
        | Item::Record(_)
        | Item::Tagged(_)
        | Item::Nested(_)
        | Item::Owned(_)
        | Item::Uninhabited(_) => decode::error(Root::Local),
    }
}

/// Names the item and the prefix reader used by both cursor operations.
fn item_reader(
    layouts: &Layouts,
    sequence: &Sequence,
    current: &[String],
) -> Result<(Source, Source, Reference), RenderError> {
    let mut item = Source::EMPTY;
    let mut read = Source::EMPTY;
    let error = item_failure(&sequence.item);
    match &sequence.item {
        Item::Fixed(Element::Scalar(scalar)) => {
            item.text(layout::scalar_type(*scalar))?;
            decode::write_scalar(&mut read, Root::Local, *scalar)?;
        }
        Item::Fixed(Element::Layout(index)) => {
            structure::write_name(&mut item, current, layouts, *index)?;
            read.append(&item)?;
            read.text("::decode")?;
        }
        Item::Compact(carrier) => {
            item.name(carrier.reference(Root::Local))?;
            read.append(&item)?;
            read.text("::decode")?;
        }
        Item::Borrowed(borrowed) => {
            item.text(match borrowed {
                Borrowed::Bytes(_) => "&'input [u8]",
                Borrowed::Text => "&'input str",
            })?;
            read.name(borrowed.reader())?;
        }
        Item::Variant(variant) => {
            item.name(variant.reference(Root::Local, "Variant"))?;
            item.text("<'input>")?;
            read.name(variant.reference(Root::Local, "read"))?;
        }
        Item::Record(record) => {
            let native = record.native(Root::Local);
            item.name(native.clone())?;
            if record.is_borrowed() {
                item.text("<'input>")?;
            }
            read.name(native)?;
            read.text("::read")?;
        }
        Item::Tagged(tagged) => {
            item.name(tagged.reference(Root::Local))?;
            item.text("<'input>")?;
            read.name(tagged.reader())?;
        }
        Item::Owned(record) => {
            item.name(record.native())?;
            read.text("read_item")?;
        }
        Item::Nested(cursor) => {
            cursor.write_type(&mut item, Root::Local)?;
            read.name(cursor.native(Root::Local))?;
            read.text("::read_event")?;
        }
        Item::Uninhabited(_) => {
            item.name(Reference::new(Root::Core, &["convert", "Infallible"]))?;
            read.text("|_input| Err::<(Infallible, &[u8]), _>(")?;
            read.name(error.clone())?;
            read.text("::InvalidTag)")?;
        }
    }
    Ok((item, read, error))
}
