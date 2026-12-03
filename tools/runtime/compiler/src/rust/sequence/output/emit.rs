//! The generated native decoders and their frozen C entry points.

use crate::rust::import::{Reference, Root};
use crate::rust::sequence::output::{self, Encoding, Member, Output, Outputs};
use crate::rust::source::{Package, Source};
use crate::rust::{RenderError, export, sequence};

mod text;

/// Registers a use of the shared metadata sequence field reader.
pub(crate) fn require_field(package: &mut Package) -> Result<(), RenderError> {
    let path = [sequence::SEQUENCE, "output"].map(String::from);
    let module = package.module(&path)?;
    let _: bool = module.locals.insert(String::from("read_field"));
    Ok(())
}

/// Writes the registry and its native decoders.
pub(crate) fn write_interface(package: &mut Package, outputs: &Outputs) -> Result<(), RenderError> {
    let sequence = package.module(&[String::from(sequence::SEQUENCE)])?;
    if sequence.doc.is_empty() {
        sequence.doc = String::from("The sequence encodings and cursors.");
    }
    let path = [sequence::SEQUENCE, "output"].map(String::from);
    let common = package.module(&path)?;
    common.doc = String::from("The decoding of views that hold one sequence.");
    let fields = common.locals.contains("read_field");
    if fields {
        common.items.text("use metadata::depth::Depth;\n")?;
    }
    if outputs.has_registry() {
        common.items.text(text::REGISTRY_IMPORTS)?;
    } else {
        common.items.text("use metadata::value::WalkError;\n")?;
    }
    common.items.text(text::IMPORTS)?;
    if fields || outputs.has_item_error() {
        common.items.text("\nuse crate::fixed::DecodeError;\n\n")?;
    }
    common.items.text(text::OUTPUT_BEFORE_ITEM)?;
    if outputs.has_item_error() {
        common.items.text(text::ITEM_ERROR)?;
    }
    common.items.text(text::OUTPUT_AFTER_ITEM)?;
    if outputs.has_optional_bytes()
        || outputs.operations.iter().any(|operation| operation.encoding == Encoding::Bytes)
    {
        common.items.text(text::BYTE_SEQUENCE)?;
    }
    if outputs.has_optional_bytes() {
        common.items.text(text::OPTIONAL_BYTES)?;
    }
    if outputs.has_items() {
        common.items.text(text::VARIANT_SEQUENCE)?;
        write_items(package, outputs)?;
    }
    if outputs.has_registry() {
        package.module(&path)?.items.text(text::WALK)?;
        if fields {
            package.module(&path)?.items.text(text::FIELD)?;
        }
    }
    for output in &outputs.operations {
        document(package, output)?;
        let module = package.module(&output.module)?;
        let _: bool = module.locals.insert(String::from("decode"));
        write_decoder(&mut module.items, output, outputs)?;
    }
    Ok(())
}

/// Writes the readers of the admitted variant items.
fn write_items(package: &mut Package, outputs: &Outputs) -> Result<(), RenderError> {
    let path = [sequence::SEQUENCE, "output", "item"].map(String::from);
    package.module(&path)?.doc = String::from("The typed readers of sequence items.");
    for item in &outputs.items {
        let entry = [sequence::SEQUENCE, "output", "item", &item.module()].map(String::from);
        let module = package.module(&entry)?;
        module.doc = format!("The variant item with scale-info id {}.", item.id().get());
        output::item::write(&mut module.items, item)?;
    }
    Ok(())
}

/// Writes one native decoder, using the shared sequence decoder and registry.
fn write_decoder(
    writer: &mut Source,
    output: &Output,
    outputs: &Outputs,
) -> Result<(), RenderError> {
    writer.doc("", "///", &format!("Decodes the complete result of `{}`.", output.source))?;
    let optional = output.encoding == Encoding::OptionalBytes;
    writer.text("pub fn decode(encoded: &[u8]) -> Result<")?;
    if optional {
        writer.text("Option<")?;
    }
    writer.name(Reference::new(Root::Local, &[sequence::SEQUENCE, "output", "DecodedSequence"]))?;
    writer.text("<'_>")?;
    if optional {
        writer.text(">")?;
    }
    writer.text(", ")?;
    writer.name(Reference::new(Root::Local, &[sequence::SEQUENCE, "output", "SequenceError"]))?;
    writer.text("> {\n    ")?;
    match &output.encoding {
        Encoding::Bytes | Encoding::OptionalBytes => {
            let name = if optional { "decode_optional_bytes" } else { "decode_bytes" };
            writer.name(Reference::new(Root::Local, &[sequence::SEQUENCE, "output", name]))?;
            writer.text("(encoded)\n}\n")
        }
        Encoding::Variant(item) => {
            writer.name(Reference::new(
                Root::Local,
                &[sequence::SEQUENCE, "output", "decode_variants"],
            ))?;
            writer.text("(encoded, ")?;
            let reader = outputs.item(*item).ok_or(RenderError::Malformed)?;
            let payload = reader.payload_module().is_some();
            if payload {
                writer.text("|input| ")?;
            }
            let module = reader.module();
            writer.name(Reference::new(
                Root::Local,
                &[sequence::SEQUENCE, "output", "item", &module, "read"],
            ))?;
            if payload {
                writer.text("(input).map(|(_, rest)| rest)")?;
            }
            writer.text(")\n}\n")
        }
        Encoding::Registry { root, length } => {
            writer.name(Reference::new(Root::Local, &[sequence::SEQUENCE, "output", "decode"]))?;
            writer.text("(encoded, &")?;
            writer.name(Reference::new(Root::Local, &["wire_registry", "REGISTRY"]))?;
            writer.text(", ")?;
            writer.name(Reference::new(Root::Metadata, &["registry", "TypeId"]))?;
            let length = match length {
                Some(length) => format!("Some({length})"),
                None => String::from("None"),
            };
            writer.line(format_args!("::new({}), {length})\n}}\n", root.get()))
        }
    }
}

/// Writes the C decoders and any single-field C carriers.
pub(crate) fn write_exports(package: &mut Package, outputs: &Outputs) -> Result<(), RenderError> {
    for output in &outputs.operations {
        document(package, output)?;
        let module = package.module(&output.module)?;
        let _: bool = module.locals.insert(output.function.clone());
        let _: bool = module.locals.insert(String::from("TYPE_TAG"));
        if output.encoding == Encoding::OptionalBytes {
            let _: bool = module.locals.insert(String::from("View"));
        }
        for member in &output.members {
            let _: bool = module.locals.insert(member.view.clone());
        }
        write_export(&mut module.items, output)?;
    }
    Ok(())
}

/// Writes the C carrier and export of one supported view.
fn write_export(writer: &mut Source, output: &Output) -> Result<(), RenderError> {
    writer.text("/// The tag of the scale-info sequence type.\n")?;
    writer.line(format_args!("const TYPE_TAG: usize = {};\n\n", output.tag))?;
    let mut cursor = Source::EMPTY;
    cursor.name(Reference::new(Root::Local, &[sequence::SEQUENCE, "Cursor"]))?;
    cursor.text("<TYPE_TAG>")?;
    let mut view = cursor;
    for member in output.members.iter().rev() {
        write_view(writer, &view, member)?;
        view = Source::EMPTY;
        view.text(&member.view)?;
    }
    if output.encoding == Encoding::OptionalBytes {
        writer.text(text::OPTIONAL_VIEW_START)?;
        writer.append(&view)?;
        writer.text(text::OPTIONAL_VIEW_END)?;
        view = Source::EMPTY;
        view.text("View")?;
    }
    signature(writer, output, &view)?;
    export::write_safety(writer, &[" the caller lends readable input and an admitted output."])?;
    writer.text("    ")?;
    writer.name(Reference::new(Root::Local, &["status", "from_result"]))?;
    writer.text("(unsafe { decode_output(encoded, output_view) })\n}\n\n")?;
    writer.doc("", "///", "Admits the output view and decodes the sequence.\n\n# Safety\n\nThe caller lends readable input and an admitted output.")?;
    writer.text("unsafe fn decode_output(encoded: ")?;
    writer.name(slice())?;
    writer.text(", output_view: ")?;
    export::write_pointer(writer, &view)?;
    writer.text(") -> Result<(), ")?;
    writer.name(export::status())?;
    writer.text("> {\n")?;
    export::write_aligned_admission(writer, "output_view")?;
    export::write_safety(writer, &[" the caller lends readable input and an admitted output."])?;
    writer.text("    unsafe { ")?;
    writer.name(Reference::new(Root::Local, &["decode", "read_output"]))?;
    writer.text("(encoded, output_view, decode_view) }\n}\n\n")?;
    write_conversion(writer, output, &view)
}

/// Writes a view's one field and checks that there is no padding.
fn write_view(writer: &mut Source, inner: &Source, member: &Member) -> Result<(), RenderError> {
    let Member { view, field } = member;
    writer.line(format_args!("/// The result in the frozen C layout.\n#[derive(Debug, Clone, Copy)]\n#[repr(C)]\npub struct {view} {{\n    /// The field containing the sequence cursor.\n    pub {field}: "))?;
    writer.append(inner)?;
    writer.text(",\n}\n\n")?;
    writer.line(format_args!("const _: () = assert!(\n    size_of::<{view}>() == 5 * size_of::<usize>()\n        && align_of::<{view}>() == align_of::<usize>()\n        && core::mem::offset_of!({view}, {field}) == 0,\n    \"the view has one cursor at offset zero\",\n);\n\n"))
}

/// Writes the signature, safety obligations and exact symbol of the C decoder.
fn signature(writer: &mut Source, output: &Output, view: &Source) -> Result<(), RenderError> {
    writer.doc("", "///", &format!("Decodes the complete result of `{}`.\n\n# Safety\n\nThe non-null, nonempty input is readable and stays valid and stable while the view is used. A non-null output pointer has storage for one writable view.", output.source))?;
    writer.line(format_args!(
        "#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {}(encoded: ",
        output.function
    ))?;
    writer.name(slice())?;
    writer.text(", output_view: ")?;
    export::write_pointer(writer, view)?;
    writer.text(") -> ")?;
    writer.name(export::status())?;
    writer.text(" {\n")
}

/// Converts the validated borrow to the complete C view.
fn write_conversion(
    writer: &mut Source,
    output: &Output,
    view: &Source,
) -> Result<(), RenderError> {
    writer.text("/// Opens the initial cursor after native decoding succeeds.\nfn decode_view(input: &[u8]) -> Result<")?;
    writer.append(view)?;
    writer.text(", ")?;
    writer.name(export::status())?;
    writer.text("> {\n    let decoded = ")?;
    let mut decode = output.module.clone();
    decode.push(String::from("decode"));
    writer.name(Reference { root: Root::Interface, path: decode })?;
    writer.text("(input).map_err(")?;
    writer.name(Reference::new(Root::Local, &["decode", "sequence_status"]))?;
    writer.text(")?;\n")?;
    if output.encoding == Encoding::OptionalBytes {
        writer.text("    let (kind, cursor) = match decoded {\n        Some(decoded) => (1, ")?;
        writer.name(Reference::new(Root::Local, &[sequence::SEQUENCE, "Cursor"]))?;
        writer.text("::start_bytes(decoded.encoded)),\n        None => (0, ")?;
        writer.name(Reference::new(Root::Local, &[sequence::SEQUENCE, "Cursor"]))?;
        writer.text("::INACTIVE),\n    };\n")?;
    } else {
        write_cursor(writer)?;
    }
    let mut value = String::from("cursor");
    for Member { view: carrier, field } in output.members.iter().rev() {
        value = format!("{carrier} {{ {field}: {value} }}");
    }
    if output.encoding == Encoding::OptionalBytes {
        value = format!("View {{ kind, padding: [0; size_of::<usize>() - 1], value: {value} }}");
    }
    writer.line(format_args!("    Ok({value})\n}}\n"))
}

/// Writes the borrow and cursor start for a required sequence.
fn write_cursor(writer: &mut Source) -> Result<(), RenderError> {
    writer.text("    let remaining = ")?;
    writer.name(slice())?;
    writer.text(
        " { ptr: decoded.encoded.as_ptr(), len: decoded.encoded.len() };\n    let cursor = ",
    )?;
    writer.name(Reference::new(Root::Local, &[sequence::SEQUENCE, "Cursor"]))?;
    writer.text("::start(decoded.length, remaining);\n")
}

/// Names the frozen C input slice.
fn slice() -> Reference {
    Reference::new(Root::CInterface, &["slice", "Slice"])
}

/// Documents any modules introduced by the output.
fn document(package: &mut Package, output: &Output) -> Result<(), RenderError> {
    let family = output.module.get(..1).ok_or(RenderError::Malformed)?;
    let family = package.module(family)?;
    if family.doc.is_empty() {
        family.doc = String::from("The runtime results, by namespace.");
    }
    let namespace = output.module.get(..2).ok_or(RenderError::Malformed)?;
    let namespace = package.module(namespace)?;
    if namespace.doc.is_empty() {
        let (name, _) = output.source.split_once("::").ok_or(RenderError::Malformed)?;
        namespace.doc = format!("The results of `{name}`.");
    }
    let module = package.module(&output.module)?;
    if module.doc.is_empty() {
        module.doc = format!("The operation `{}`.", output.source);
    }
    Ok(())
}
