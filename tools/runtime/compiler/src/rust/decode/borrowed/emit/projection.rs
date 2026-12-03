//! C publication of admitted borrowed records.

use crate::growth;
use crate::rust::decode::borrowed::{Kind, Output, Record, emit};
use crate::rust::decode::variant::event::geometry::Extent;
use crate::rust::import::{Reference, Root};
use crate::rust::source::Source;
use crate::rust::{self, RenderError, export, layout, sequence};

/// The C byte offset and preceding alignment bytes of one field.
#[derive(Debug, Clone, Copy)]
struct Member {
    offset: Extent,
    gap: Extent,
}

const _: () = assert!(size_of::<Member>() == 16, "one offset extent and one gap extent");

/// Declares the C layout and its one publication routine.
pub(crate) fn write(writer: &mut Source, record: &Record) -> Result<(), RenderError> {
    let RecordLayout { members, end: size, align, tail } = record_layout(record)?;
    // reason: the layout has one member for each entry in the admitted record.
    let fields = record.fields.iter().zip(&members);
    writer.doc("", "///", &format!("The layout of `{}`.", record.foreign.name))?;
    if !record.padded() {
        writer.text("#[derive(Clone, Copy)]\n")?;
    }
    writer.text("#[repr(C)]\npub struct View {\n")?;
    for ((field, kind), member) in fields.clone() {
        if !member.gap.is_zero() {
            writer.line(format_args!(
                "    /// Initialized alignment bytes before the C field.\n    before_{field}: [u8; {}],\n",
                member.gap
            ))?;
        }
        write_field(writer, field, kind)?;
    }
    if !tail.is_zero() {
        writer.line(format_args!(
            "    /// Initialized alignment bytes at the end of the C view.\n    tail: [u8; {tail}],\n"
        ))?;
    }
    writer.text("}\n\n")?;
    write_layout(writer, record, &members, size, align)?;
    writer.text("impl From<&")?;
    writer.name(emit::native(Root::Interface, record))?;
    writer.text("<'_>> for View {\n    fn from(value: &")?;
    writer.name(emit::native(Root::Interface, record))?;
    writer.text("<'_>) -> Self {\n        Self {\n")?;
    for ((field, kind), member) in fields {
        if !member.gap.is_zero() {
            writer.line(format_args!("            before_{field}: [0; {}],\n", member.gap))?;
        }
        write_value(writer, field, kind)?;
    }
    if !tail.is_zero() {
        writer.line(format_args!("            tail: [0; {tail}],\n"))?;
    }
    writer.text("        }\n    }\n}\n")
}

/// Computed layout of a borrowed C record.
struct RecordLayout {
    /// The offset and preceding padding of each field.
    members: Vec<Member>,
    /// The aligned total byte width.
    end: Extent,
    /// The maximum field alignment.
    align: Extent,
    /// The trailing padding bytes.
    tail: Extent,
}

/// Computes the C offsets, total size, alignment and trailing padding on both pointer widths.
fn record_layout(record: &Record) -> Result<RecordLayout, RenderError> {
    let mut members = Vec::new();
    let mut size = Extent::ZERO;
    let mut align = Extent::ONE;
    for (_, kind) in &record.fields {
        let (width, alignment) = match *kind {
            Kind::Scalar(scalar) => {
                let width = Extent::same(layout::scalar_bytes(scalar));
                (width, width)
            }
            Kind::CompactU32 => (Extent::same(4), Extent::same(4)),
            Kind::Text => (Extent::SLICE, Extent::WORD),
            Kind::Bytes(_) | Kind::Items { module: _, tag: _ } => (Extent::CURSOR, Extent::WORD),
        };
        let offset = size.round(alignment)?;
        let gap = offset.subtract(size)?;
        size = offset.add(width)?;
        align = align.max(alignment);
        growth::push(&mut members, Member { offset, gap }, rust::MAX_ITEMS)
            .map_err(RenderError::Growth)?;
    }
    let end = size.round(align)?;
    let tail = end.subtract(size)?;
    Ok(RecordLayout { members, end, align, tail })
}

/// Writes a C field of a borrowed record.
fn write_field(writer: &mut Source, field: &str, kind: &Kind) -> Result<(), RenderError> {
    writer.doc("    ", "///", &format!("The C field `{field}`."))?;
    writer.line(format_args!("    {field}: "))?;
    match kind {
        Kind::Scalar(scalar) => writer.text(layout::scalar_type(*scalar))?,
        Kind::CompactU32 => writer.text("u32")?,
        Kind::Text => writer.name(slice())?,
        Kind::Items { module: _, tag } | Kind::Bytes(tag) => {
            writer.name(Reference::new(Root::Local, &[sequence::SEQUENCE, "Cursor"]))?;
            writer.line(format_args!("<{tag}>"))?;
        }
    }
    writer.text(",\n")
}

/// Converts one field without retaining more than its original bytes.
fn write_value(writer: &mut Source, field: &str, kind: &Kind) -> Result<(), RenderError> {
    writer.line(format_args!("            {field}: "))?;
    match kind {
        Kind::Scalar(_) | Kind::CompactU32 => writer.line(format_args!("value.{field}"))?,
        Kind::Text => {
            writer.name(slice())?;
            writer.line(format_args!(
                " {{ ptr: value.{field}.as_ptr(), len: value.{field}.len() }}"
            ))?;
        }
        Kind::Bytes(_) => {
            writer.name(Reference::new(Root::Local, &[sequence::SEQUENCE, "Cursor"]))?;
            writer.line(format_args!("::start_bytes(value.{field})"))?;
        }
        Kind::Items { module: _, tag: _ } => {
            writer.line(format_args!("{{ let (count, bytes) = value.{field}.remaining(); "))?;
            writer.name(Reference::new(Root::Local, &[sequence::SEQUENCE, "Cursor"]))?;
            writer.text("::start(count, ")?;
            writer.name(slice())?;
            writer.text(" { ptr: bytes.as_ptr(), len: bytes.len() }) }")?;
        }
    }
    writer.text(",\n")
}

/// Pins the size, alignment, and named offsets in both C layouts.
fn write_layout(
    writer: &mut Source,
    record: &Record,
    members: &[Member],
    size: Extent,
    align: Extent,
) -> Result<(), RenderError> {
    writer.line(format_args!(
        "const _: () = {{\n    assert!(size_of::<View>() == {size} && align_of::<View>() == {align}, \"the C view's size and alignment\");\n"
    ))?;
    // reason: there is one member per admitted record field.
    for ((field, _), member) in record.fields.iter().zip(members) {
        writer.line(format_args!(
            "    assert!(core::mem::offset_of!(View, {field}) == {}, \"the C offset of {field}\");\n",
            member.offset
        ))?;
    }
    writer.text("};\n\n")
}

/// Writes one frozen C result signature and admits its inputs before publication.
pub(crate) fn write_export(
    writer: &mut Source,
    output: &Output,
    record: &Record,
) -> Result<(), RenderError> {
    let borrowed = output.embedded.is_none();
    let lifetime = if borrowed {
        "\n- The input stays readable and unwritten for all uses of the result."
    } else {
        ""
    };
    writer.doc("", "///", &format!("Decodes `{}`.\n\n# Safety\n- A non-null destination is aligned and writable for one view.{lifetime}", output.source))?;
    writer.line(format_args!(
        "#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {}(\n",
        output.function
    ))?;
    if borrowed {
        writer.text("    encoded: ")?;
        writer.name(slice())?;
        writer.text(",\n")?;
    }
    writer.text("    output: ")?;
    let mut ty = Source::EMPTY;
    ty.name(emit::reference(Root::Local, &record.foreign, "View"))?;
    export::write_pointer(writer, &ty)?;
    writer.text(",\n) -> ")?;
    writer.name(export::status())?;
    writer.text(" {\n")?;
    export::write_safety(
        writer,
        &[" the caller guarantees the pointers under the export contract."],
    )?;
    writer.text("    ")?;
    writer.name(Reference::new(Root::Local, &["status", "from_result"]))?;
    if borrowed {
        writer.text("(unsafe { decode_output(encoded, output) })\n}\n\n")?;
    } else {
        writer.text("(unsafe { decode_output(output) })\n}\n\n")?;
    }
    write_decode_helper(writer, output, &ty)
}

/// Writes the private admission and decoding helper of a borrowed view export.
fn write_decode_helper(
    writer: &mut Source,
    output: &Output,
    ty: &Source,
) -> Result<(), RenderError> {
    let borrowed = output.embedded.is_none();
    writer.doc("", "///", "Admits the destination and decodes the view.\n\n# Safety\n\nThe caller guarantees the pointers under the export contract.")?;
    writer.text("unsafe fn decode_output(\n")?;
    if borrowed {
        writer.text("    encoded: ")?;
        writer.name(slice())?;
        writer.text(",\n")?;
    }
    writer.text("    output: ")?;
    export::write_pointer(writer, ty)?;
    writer.text(",\n) -> Result<(), ")?;
    writer.name(export::status())?;
    writer.text("> {\n")?;
    if borrowed {
        export::write_safety(
            writer,
            &[" the caller lends initialized bytes for all uses of the view."],
        )?;
        writer.text("    let input = unsafe { encoded.bytes() }.map_err(")?;
        writer.name(export::status())?;
        writer.text("::extent)?;\n")?;
    }
    export::write_aligned_admission(writer, "output")?;
    if borrowed {
        writer.text("    let _: ")?;
        writer.name(Reference::new(Root::CInterface, &["range", "Separated"]))?;
        writer.text(" = ")?;
        writer.name(Reference::new(Root::CInterface, &["range"]))?;
        writer.text("::admit([")?;
        writer.name(Reference::new(Root::CInterface, &["range", "Extent"]))?;
        writer.text("::pointee(Some(output))], [encoded.extent()]).map_err(")?;
        writer.name(export::status())?;
        writer.text("::ranges)?;\n")?;
    }
    let mut path = output.module.clone();
    path.push(String::from("decode"));
    writer.text("    let value = ")?;
    writer.name(Reference { root: Root::Interface, path })?;
    let argument = if borrowed { "input" } else { "" };
    writer.line(format_args!("({argument}).map_err("))?;
    writer.name(Reference::new(Root::Local, &[emit::RESULTS, "status"]))?;
    writer.text(")?;\n    let view = ")?;
    writer.append(ty)?;
    writer.text("::from(&value);\n")?;
    export::write_safety(
        writer,
        &[" the admitted destination is writable and disjoint from the input."],
    )?;
    writer.text("    unsafe { output.write(view) };\n    Ok(())\n}\n")
}

/// Names the C byte slice.
fn slice() -> Reference {
    Reference::new(Root::CInterface, &["slice", "Slice"])
}
