//! Native prefix readers and the frozen C publication of owned records.

use crate::model::operation::OperationKind;
use crate::rust::decode::owned::field::Representation;
use crate::rust::decode::owned::{Encoding, Field, Output, Record, Records, ResultKind, option};
use crate::rust::decode::variant::{self, scalar};
use crate::rust::decode::{self, optional};
use crate::rust::import::{Reference, Root};
use crate::rust::layout::{Element, Layouts};
use crate::rust::naming::ItemPath;
use crate::rust::sequence::compact;
use crate::rust::source::{Package, Source};
use crate::rust::{RenderError, export, package, runtime_input, storage};

/// The point after which emitting both locals and field initializers exceeds FN-1.
const MAX_PREFIX_LOCALS: usize = 28;

/// Emits the native types and complete-input decoders.
pub(crate) fn write_interface(
    package: &mut Package,
    layouts: &Layouts,
    records: &Records,
) -> Result<(), RenderError> {
    for value in &records.records {
        match value {
            ResultKind::Record(record) => write_native_record(package, layouts, record)?,
            ResultKind::Variant(record) => scalar::write_native(package, record)?,
            ResultKind::Optional(option) => write_native_record(package, layouts, &option.record)?,
        }
    }
    for output in &records.outputs {
        document(package, output)?;
        let record = records.records.get(output.record).ok_or(RenderError::Malformed)?;
        let module = package.module(&output.module)?;
        if !module.locals.insert(String::from("decode")) {
            return Err(RenderError::ImportCollision);
        }
        write_decoder(&mut module.items, output, record)?;
    }
    Ok(())
}

/// Writes the native decode operation using the owning whole-input reader.
fn write_decoder(
    writer: &mut Source,
    output: &Output,
    record: &ResultKind,
) -> Result<(), RenderError> {
    let ty = record.native().reference(Root::Local);
    let optional = matches!(record, ResultKind::Optional(_));
    writer.doc("", "///", &format!("Decodes all of the SCALE result of `{}`.", output.source))?;
    writer.text("pub fn decode(input: &[u8]) -> Result<")?;
    if optional {
        writer.text("Option<")?;
    }
    writer.name(ty.clone())?;
    if optional {
        writer.text(">")?;
    }
    writer.text(", ")?;
    writer.name(decode::error(Root::Local))?;
    writer.text("> {\n    ")?;
    if optional {
        let mut reader = Source::EMPTY;
        reader.name(ty)?;
        reader.text("::read")?;
        return optional::write_whole(writer, Some(&reader));
    }
    writer.name(Reference::new(Root::Local, &["fixed", "complete"]))?;
    writer.text("(input, ")?;
    writer.name(ty)?;
    writer.text("::read)\n}\n")
}

/// Writes one native record and the prefix readers of its fields.
fn write_native_record(
    package: &mut Package,
    layouts: &Layouts,
    record: &Record,
) -> Result<(), RenderError> {
    if package.module(&record.path.module)?.locals.contains(&record.path.name) {
        return Ok(());
    }
    if record.fields.len() > MAX_PREFIX_LOCALS {
        write_ordered_reader(package)?;
    }
    for field in &record.fields {
        write_dependency(package, layouts, &field.encoding)?;
    }
    package::registry_docs(package, &record.path.module, &format!("`{}`", record.path.name))?;
    let module = package.module(&record.path.module)?;
    if !module.locals.insert(record.path.name.clone()) {
        return Ok(());
    }
    write_record(&mut module.items, layouts, record, Representation::Native)?;
    write_reader(&mut module.items, layouts, record)?;
    Ok(())
}

/// Emits a shared optional or fieldless prefix reader once per registry type.
fn write_dependency(
    package: &mut Package,
    layouts: &Layouts,
    encoding: &Encoding,
) -> Result<(), RenderError> {
    match encoding {
        Encoding::Optional(Element::Layout(index)) => {
            optional::write_prefix(package, layouts, *index)
        }
        Encoding::Optional(Element::Scalar(scalar)) => {
            optional::write_scalar_prefix(package, *scalar)
        }
        Encoding::Compact(carrier) => compact::write(package, layouts, carrier),
        Encoding::Tag(tag) => {
            let name = &tag.path.name;
            let description = format!("The variants of `{name}`.");
            package::registry_docs(package, &tag.path.module, &description)?;
            let module = package.module(&tag.path.module)?;
            if tag.reused {
                if module.locals.insert(String::from("read_tag")) {
                    module.items.text("\n")?;
                    variant::write_kind_reader(&mut module.items, name, "", &tag.variants)?;
                }
            } else if module.locals.insert(name.clone()) {
                variant::write_kind(&mut module.items, name, "", &description, &tag.variants)?;
            }
            Ok(())
        }
        Encoding::Fixed(_) | Encoding::CompactRecord(_) => Ok(()),
    }
}

/// Writes either the native record or its corresponding C fields with explicit padding.
fn write_record(
    writer: &mut Source,
    layouts: &Layouts,
    record: &Record,
    representation: Representation,
) -> Result<(), RenderError> {
    let name = &record.path.name;
    let foreign = representation.is_foreign();
    if foreign {
        writer.doc("", "///", &format!("The frozen C layout `{}`.", record.c_name))?;
        if representation == Representation::ForeignCopy {
            writer.text("#[derive(Clone, Copy)]\n")?;
        }
        writer.text("#[repr(C)]\n")?;
    } else {
        writer.doc("", "///", &format!("The decoded `{name}`."))?;
        writer.text("#[derive(Debug, Clone, Copy)]\n")?;
    }
    writer.line(format_args!("pub struct {name} {{\n"))?;
    for field in &record.fields {
        let field_name = &field.name;
        if foreign && field.padding != 0 {
            writer.doc("    ", "///", &format!("The initialized gap before `{field_name}`."))?;
            writer.line(format_args!(
                "    pub padding_before_{field_name}: [u8; {}],\n",
                field.padding
            ))?;
        }
        writer.doc("    ", "///", &format!("The decoded `{field_name}` field."))?;
        writer.line(format_args!("    pub {field_name}: "))?;
        field.encoding.write_type(writer, layouts, representation)?;
        writer.text(",\n")?;
    }
    if foreign && record.tail_padding != 0 {
        let tail = record.tail_padding;
        writer.line(format_args!("    /// The initialized alignment bytes at the end of the record.\n    pub tail_padding: [u8; {tail}],\n"))?;
    }
    writer.text("}\n\n")
}

/// Writes a type's prefix decoder in metadata field order.
fn write_reader(
    writer: &mut Source,
    layouts: &Layouts,
    record: &Record,
) -> Result<(), RenderError> {
    let name = &record.path.name;
    writer.line(format_args!("impl {name} {{\n"))?;
    writer.doc("    ", "///", "Reads all fields from the start of the SCALE encoding.")?;
    writer.text("    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), ")?;
    writer.name(decode::error(Root::Local))?;
    writer.text("> {\n")?;
    if record.fields.len() > MAX_PREFIX_LOCALS {
        return write_ordered_fields(writer, layouts, record);
    }
    writer.text("        let rest = input;\n")?;
    for field in &record.fields {
        writer.line(format_args!("        let (decoded_{}, rest) = ", field.name))?;
        field.encoding.write_read(writer, layouts)?;
        writer.text("(rest)?;\n")?;
    }
    writer.text("        Ok((Self { ")?;
    for field in &record.fields {
        let field_name = &field.name;
        let access = if matches!(field.encoding, Encoding::Compact(_)) { ".value" } else { "" };
        writer.line(format_args!("{field_name}: decoded_{field_name}{access}, "))?;
    }
    writer.text("}, rest))\n    }\n}\n")
}

/// Writes the prefix reader for a composite with many fields.
fn write_ordered_fields(
    writer: &mut Source,
    layouts: &Layouts,
    record: &Record,
) -> Result<(), RenderError> {
    let mut readers: Vec<&Field> = Vec::new();
    for field in &record.fields {
        if readers.iter().any(|reader| reader.encoding == field.encoding) {
            continue;
        }
        writer.line(format_args!("        let read_{} = ", field.name))?;
        field.encoding.write_read(writer, layouts)?;
        writer.text(";\n")?;
        crate::growth::push(&mut readers, field, crate::rust::MAX_ITEMS)
            .map_err(RenderError::Growth)?;
    }
    writer.text("        let mut rest = input;\n        let value = Self {\n")?;
    for field in &record.fields {
        let reader = readers
            .iter()
            .find(|reader| reader.encoding == field.encoding)
            .ok_or(RenderError::Malformed)?;
        let access = if matches!(field.encoding, Encoding::Compact(_)) { ".value" } else { "" };
        writer.line(format_args!("            {}: ", field.name))?;
        writer.name(Reference::new(Root::Local, &["fixed", "read_field"]))?;
        writer.line(format_args!("(&mut rest, read_{})?{access},\n", reader.name))?;
    }
    writer.text("        };\n        Ok((value, rest))\n    }\n}\n")
}

/// Writes the common field reader with a mutable slot for the remaining input.
fn write_ordered_reader(package: &mut Package) -> Result<(), RenderError> {
    let module = package.module(&[String::from("fixed")])?;
    if module.locals.insert(String::from("read_field")) {
        module.items.text(
            "/// Reads one field and advances the rest of the SCALE encoding.\npub(crate) fn read_field<'input, T, F: FnOnce(&'input [u8]) -> Result<(T, &'input [u8]), DecodeError>>(rest: &mut &'input [u8], read: F) -> Result<T, DecodeError> {\n    let (value, after) = read(rest)?;\n    *rest = after;\n    Ok(value)\n}\n\n",
        )?;
    }
    Ok(())
}

/// Emits C carriers and the corresponding caller-facing decode exports.
pub(crate) fn write_exports(
    package: &mut Package,
    layouts: &Layouts,
    records: &Records,
) -> Result<(), RenderError> {
    if !records.records.is_empty() {
        let results = package.module(&[String::from("results")])?;
        if results.doc.is_empty() {
            results.doc = String::from("C representations of decoded results.");
        }
    }
    for value in &records.records {
        match value {
            ResultKind::Record(record) => {
                write_foreign_record(package, layouts, record, Representation::Foreign)?;
            }
            ResultKind::Variant(record) => scalar::write_carrier(package, record)?,
            ResultKind::Optional(record) => {
                write_foreign_record(
                    package,
                    layouts,
                    &record.record,
                    Representation::ForeignCopy,
                )?;
                option::write_mirror(package, record)?;
            }
        }
    }
    for output in &records.outputs {
        document(package, output)?;
        let record = records.records.get(output.record).ok_or(RenderError::Malformed)?;
        let module = package.module(&output.module)?;
        let _: bool = module.locals.insert(output.function.clone());
        write_export(&mut module.items, output, record.foreign())?;
    }
    Ok(())
}

/// Writes one frozen record and its field conversions.
fn write_foreign_record(
    package: &mut Package,
    layouts: &Layouts,
    record: &Record,
    representation: Representation,
) -> Result<(), RenderError> {
    for field in &record.fields {
        if let Encoding::Optional(element) = &field.encoding {
            optional::write_mirror(package, layouts, element)?;
        }
    }
    let module = package.module(&record.foreign.module)?;
    module.doc = format!("The C layout `{}`.", record.c_name);
    if !module.locals.insert(record.foreign.name.clone()) {
        return Ok(());
    }
    let writer = &mut module.items;
    write_record(writer, layouts, record, representation)?;
    write_assertions(writer, record)?;
    write_conversion(writer, layouts, record)?;
    Ok(())
}

/// Pins the generated carrier to the C size, alignment and field offsets.
fn write_assertions(writer: &mut Source, record: &Record) -> Result<(), RenderError> {
    let name = &record.foreign.name;
    let size = record.size;
    let align = record.align;
    writer.line(format_args!("const _: () = {{\n    assert!(size_of::<{name}>() == {size} && align_of::<{name}>() == {align}, \"the frozen C size and alignment\");\n"))?;
    for field in &record.fields {
        writer.line(format_args!(
            "    assert!(core::mem::offset_of!({name}, {}) == {}, \"the frozen C offset\");\n",
            field.name, field.offset
        ))?;
    }
    writer.text("};\n\n")
}

/// Writes the conversion, including every byte of the published layout.
fn write_conversion(
    writer: &mut Source,
    layouts: &Layouts,
    record: &Record,
) -> Result<(), RenderError> {
    let native = record.path.reference(Root::Interface);
    writer.text("impl From<")?;
    writer.name(native.clone())?;
    writer.line(format_args!("> for {} {{\n    fn from(value: ", record.foreign.name))?;
    writer.name(native)?;
    writer.text(") -> Self {\n        Self {\n")?;
    for field in &record.fields {
        let name = &field.name;
        if field.padding != 0 {
            writer.line(format_args!(
                "            padding_before_{name}: [0; {}],\n",
                field.padding
            ))?;
        }
        writer.line(format_args!("            {name}: "))?;
        field.encoding.write_conversion(writer, layouts, name)?;
    }
    if record.tail_padding != 0 {
        let tail = record.tail_padding;
        writer.line(format_args!("            tail_padding: [0; {tail}],\n"))?;
    }
    writer.text("        }\n    }\n}\n")
}

/// Uses the existing disjoint and aligned whole-result publication.
fn write_export(writer: &mut Source, output: &Output, path: &ItemPath) -> Result<(), RenderError> {
    writer.doc("", "///", &format!("Decodes the SCALE result of `{}`.\n\n# Safety\n\nThe non-null, nonempty input must be readable and stable. The non-null destination must be writable for one result.", output.source))?;
    let mirror = path.reference(Root::Local);
    let mut destination = Source::EMPTY;
    destination.name(mirror.clone())?;
    writer.line(format_args!(
        "#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {}(encoded: ",
        output.function
    ))?;
    writer.name(Reference::new(Root::CInterface, &["slice", "Slice"]))?;
    writer.text(", output_value: ")?;
    export::write_pointer(writer, &destination)?;
    writer.text(") -> ")?;
    writer.name(export::status())?;
    writer.text(" {\n")?;
    export::write_safety(writer, &[" the caller lends the input and writable destination."])?;
    writer.text("    ")?;
    writer.name(Reference::new(Root::Local, &["status", "from_result"]))?;
    writer.text("(unsafe { decode_output(encoded, output_value) })\n}\n\n")?;
    writer.doc("", "///", "Admits the destination and decodes the record.\n\n# Safety\n\nThe caller lends the input and writable destination.")?;
    writer.text("unsafe fn decode_output(encoded: ")?;
    writer.name(Reference::new(Root::CInterface, &["slice", "Slice"]))?;
    writer.text(", output_value: ")?;
    export::write_pointer(writer, &destination)?;
    writer.text(") -> Result<(), ")?;
    writer.name(export::status())?;
    writer.text("> {\n")?;
    export::write_safety(writer, &[" the caller lends the input and writable destination."])?;
    writer.text("    unsafe { ")?;
    writer.name(Reference::new(Root::Local, &[decode::export::DECODE, "read_layout"]))?;
    writer.text("(encoded, output_value, |input| ")?;
    let mut decoder = output.module.clone();
    decoder.push(String::from("decode"));
    writer.name(Reference { root: Root::Interface, path: decoder })?;
    writer.text("(input).map(")?;
    writer.name(mirror)?;
    writer.text("::from)) }\n}\n")
}

/// Documents the operation in the package that owns its entry point.
fn document(package: &mut Package, output: &Output) -> Result<(), RenderError> {
    if output.kind == OperationKind::Storage {
        storage::describe(package, &output.module, &output.namespace)?;
        package.module(&output.module)?.doc = format!("The storage entry `{}`.", output.source);
    } else {
        runtime_input::document(package, &output.module, &output.namespace, &output.source)?;
    }
    Ok(())
}
