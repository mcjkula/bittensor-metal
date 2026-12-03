//! The shared C event record, its prefix reader and the frozen cursor exports.

use crate::header::layout::Scalar;
use crate::rust::decode::variant::event::geometry::Extent;
use crate::rust::decode::variant::event::outer::Cursors;
use crate::rust::import::{Reference, Root};
use crate::rust::sequence::{self, export};
use crate::rust::source::{Package, Source};
use crate::rust::{RenderError, decode};

/// The module containing the record returned by both cursor exports.
const MODULE: [&str; 2] = [sequence::SEQUENCE, "event_record"];

/// Writes the shared C record and each cursor's frozen next function.
pub(crate) fn write_exports(cursors: &Cursors, package: &mut Package) -> Result<(), RenderError> {
    let path = MODULE.map(String::from);
    let [sequence, record] = &path;
    let union = package.module(&[sequence.clone(), record.clone(), String::from("payload")])?;
    union.doc = String::from("The frozen union of the runtime's pallet events.");
    let _: bool = union.locals.insert(String::from("Payload"));
    let (payload, event_alignment) = write_union(cursors, &mut union.items)?;
    let module = package.module(&path)?;
    module.doc = String::from("The frozen C representation of a FRAME event record.");
    for local in ["EventRecord", "RuntimeEvent", "read", "read_pallet"] {
        let _: bool = module.locals.insert(String::from(local));
    }
    write_record(cursors, &mut module.items, payload, event_alignment)?;
    write_reader(cursors, &mut module.items, payload, event_alignment)?;

    let mut item = Source::EMPTY;
    item.name(reference("EventRecord"))?;
    let mut reader = Source::EMPTY;
    reader.name(Reference::new(Root::CInterface, &["slice", "aligned"]))?;
    reader.text(", ")?;
    reader.name(reference("read"))?;
    for parent in &cursors.parents {
        let parent_module =
            package.module(&[String::from(sequence::SEQUENCE), parent.module.clone()])?;
        parent_module.doc = format!("The C cursor of the sequence `{}`.", parent.source);
        let _: bool = parent_module.locals.insert(parent.function.clone());
        export::write_advance(
            &mut parent_module.items,
            &parent.c_name,
            &parent.function,
            parent.tag,
            None,
            &item,
            &reader,
        )?;
    }
    Ok(())
}

/// Writes the C union and computes its width and alignment from the pallet mirrors.
fn write_union(cursors: &Cursors, writer: &mut Source) -> Result<(Extent, Extent), RenderError> {
    let mut width = Extent::ZERO;
    let mut alignment = Extent::ONE;
    writer.text("/// The C storage shared by the pallet alternatives.\n#[derive(Clone, Copy)]\n#[repr(C)]\npub(crate) union Payload {\n")?;
    for pallet in &cursors.pallets {
        width = width.max(pallet.size);
        alignment = alignment.max(pallet.align);
        let field = &pallet.field;
        writer.doc("    ", "///", &format!("The `{field}` pallet's event."))?;
        writer.line(format_args!("    pub(crate) {field}: "))?;
        writer.name(pallet.mirror.clone())?;
        writer.text(",\n")?;
    }
    let width = width.round(alignment)?;
    writer.line(format_args!("    /// The fully initialized storage before selecting a pallet.\n    pub(crate) inactive: [u8; {width}],\n}}\n\n"))?;
    writer.line(format_args!("const _: () = assert!(size_of::<Payload>() == {width} && align_of::<Payload>() == {alignment}, \"the frozen pallet union\");\n\n"))?;
    Ok((width, alignment))
}

/// Writes the tag, union, phase and topic cursor with explicit initialized padding.
fn write_record(
    cursors: &Cursors,
    writer: &mut Source,
    payload: Extent,
    event_alignment: Extent,
) -> Result<(), RenderError> {
    let event_size = event_alignment.add(payload)?;
    let event_padding = event_alignment.subtract(Extent::ONE)?;
    writer.line(format_args!(
        "/// The runtime's event tag and selected pallet event.\n#[repr(C)]\nstruct RuntimeEvent {{\n    /// The outer SCALE discriminant.\n    kind: u8,\n    /// The initialized bytes before the union.\n    padding: [u8; {event_padding}],\n    /// The pallet event.\n    value: "
    ))?;
    writer.name(union_type())?;
    writer.line(format_args!(",\n}}\n\nconst _: () = assert!(size_of::<RuntimeEvent>() == {event_size} && align_of::<RuntimeEvent>() == {event_alignment} && core::mem::offset_of!(RuntimeEvent, value) == {event_alignment}, \"the frozen runtime event\");\n\n"
    ))?;
    let (phase_size, phase_alignment) = cursors.phase.layout()?;
    let (phase_size, phase_alignment) = (Extent::same(phase_size), Extent::same(phase_alignment));
    let event_offset = phase_size.round(event_alignment)?;
    let before_event = event_offset.subtract(phase_size)?;
    let after_event = event_offset.add(event_size)?;
    let topics_offset = after_event.round(Extent::WORD)?;
    let before_topics = topics_offset.subtract(after_event)?;
    let end = topics_offset.add(Extent::CURSOR)?;
    let alignment = phase_alignment.max(event_alignment).max(Extent::WORD);
    let width = end.round(alignment)?;
    writer.text("/// The C event record returned by the sequence cursors.\n#[repr(C)]\npub struct EventRecord {\n    /// The execution phase.\n    phase: ")?;
    writer.name(cursors.phase.foreign().reference(Root::Local))?;
    writer.line(format_args!(",\n    /// The initialized bytes before the event.\n    padding_event: [u8; {before_event}],\n    /// The runtime event.\n    event: RuntimeEvent,\n    /// The initialized bytes before the topic cursor.\n    padding_topics: [u8; {before_topics}],\n    /// The borrowed topics.\n    topics: "))?;
    cursors.topics.write_type(writer, Root::Interface)?;
    let padding = width.subtract(end)?;
    writer.line(format_args!(",\n    /// The initialized bytes after the topic cursor.\n    padding: [u8; {padding}],\n}}\n\n"))?;
    writer.line(format_args!("const _: () = assert!(size_of::<EventRecord>() == {width} && align_of::<EventRecord>() == {alignment} && core::mem::offset_of!(EventRecord, phase) == 0 && core::mem::offset_of!(EventRecord, event) == {event_offset} && core::mem::offset_of!(EventRecord, topics) == {topics_offset}, \"the frozen FRAME event record\");\n\n"))
}

/// Dispatches the outer tag and decodes the two enclosing fields once.
fn write_reader(
    cursors: &Cursors,
    writer: &mut Source,
    payload: Extent,
    alignment: Extent,
) -> Result<(), RenderError> {
    writer.text("/// Reads one complete record from the front of the encoded sequence.\npub(crate) fn read(input: &[u8]) -> Result<(EventRecord, &[u8]), ")?;
    writer.name(decode::error(Root::Interface))?;
    writer.text("> {\n    let (decoded_phase, rest) = ")?;
    writer.name(cursors.phase.native().reference(Root::Interface))?;
    writer.text("::read(input)?;\n    let (kind, rest) = ")?;
    decode::write_scalar(writer, Root::Interface, Scalar::U8)?;
    writer.text("(rest)?;\n    let mut value = ")?;
    writer.name(union_type())?;
    writer
        .line(format_args!(" {{ inactive: [0; {payload}] }};\n    let rest = match kind {{\n"))?;
    for pallet in &cursors.pallets {
        writer.line(format_args!("        {} => read_pallet(rest, ", pallet.tag))?;
        writer.name(pallet.reader.clone())?;
        writer.line(format_args!(", |event| value.{} = event)?,\n", pallet.field))?;
    }
    writer.text("        _ => return Err(")?;
    writer.name(decode::error(Root::Interface))?;
    writer.text("::InvalidTag),\n    };\n    let (topics, rest) = ")?;
    writer.name(cursors.topics.native(Root::Interface))?;
    let padding = alignment.subtract(Extent::ONE)?;
    writer.line(format_args!("::read_event(rest)?;\n    let event = RuntimeEvent {{ kind, padding: [0; {padding}], value }};\n    Ok((EventRecord {{ phase: "))?;
    writer.name(cursors.phase.foreign().reference(Root::Local))?;
    writer.text("::from(decoded_phase), padding_event: [0; _], event, padding_topics: [0; _], ")?;
    cursors.topics.write_value(writer, "topics")?;
    writer.text("padding: [0; _] }, rest))\n}\n\n")?;
    write_pallet_reader(writer)
}

/// Passes one decoded pallet value straight to its C mirror.
fn write_pallet_reader(writer: &mut Source) -> Result<(), RenderError> {
    writer.text("/// Reads a pallet event into the initialized runtime event union.\nfn read_pallet<'input, T, C: From<T>, R: FnOnce(&'input [u8]) -> Result<(T, &'input [u8]), ")?;
    writer.name(decode::error(Root::Interface))?;
    writer.text(
        ">, P: FnOnce(C)>(input: &'input [u8], read: R, publish: P) -> Result<&'input [u8], ",
    )?;
    writer.name(decode::error(Root::Interface))?;
    writer.text("> {\n    let (event, rest) = read(input)?;\n    publish(C::from(event));\n    Ok(rest)\n}\n")
}

/// Names one item of the shared record module.
fn reference(name: &str) -> Reference {
    Reference::new(Root::Local, &[MODULE[0], MODULE[1], name])
}

/// Names the C union from its record's module.
fn union_type() -> Reference {
    Reference::new(Root::Local, &[sequence::SEQUENCE, "event_record", "payload", "Payload"])
}
