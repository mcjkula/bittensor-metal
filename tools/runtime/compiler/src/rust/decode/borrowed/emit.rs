//! Native readers and C projections of admitted borrowed records.

use crate::rust::decode::borrowed::{Kind, Output, Record, Records};
use crate::rust::import::{Reference, Root};
use crate::rust::naming::ItemPath;
use crate::rust::source::{Package, Source};
use crate::rust::{RenderError, decode, layout, package, sequence};

mod projection;

const RESULTS: &str = "results";

/// Writes each registry record and its native result operations.
pub(crate) fn write_interface(package: &mut Package, records: &Records) -> Result<(), RenderError> {
    if records.len() == 0 {
        return Ok(());
    }
    let results = package.module(&[String::from(RESULTS)])?;
    results.doc = String::from("Decoding failures of borrowed results.");
    let values = records.records.values().any(Record::has_values);
    let bytes = records.records.values().any(Record::has_bytes);
    if bytes {
        let imports = if values { "SequenceError, StrError" } else { "SequenceError" };
        results.items.line(format_args!("use scale::sequence::{{{imports}}};\n"))?;
    } else {
        results.items.text("use scale::sequence::StrError;\n")?;
    }
    if values {
        results.items.text("\nuse crate::{fixed, sequence};\n")?;
    }
    results.items.text("\n/// Reasons the encoding of a borrowed result was rejected.\n#[derive(Debug, Clone, Copy, PartialEq, Eq)]\npub enum DecodeError {\n")?;
    if bytes {
        results.items.text("    /// A byte sequence is malformed.\n    Bytes(SequenceError),\n")?;
    }
    if has_compact(records) {
        results.items.text(
            "    /// A compact field is malformed.\n    Compact(scale::compact::CompactError),\n",
        )?;
    }
    if values {
        results.items.text("    /// A fixed field is malformed.\n    Fixed(fixed::DecodeError),\n    /// A counted field is malformed.\n    Items(sequence::DecodeError<fixed::DecodeError>),\n    /// A UTF-8 field is malformed.\n    Text(StrError),\n")?;
    }
    results
        .items
        .text("    /// Bytes follow the final field.\n    UnexpectedTrailingBytes,\n}\n")?;
    if bytes {
        results.items.text("\n/// Reads one byte field and returns its remaining input.\n// reason: sharing the prefix reader removes at least 1090 text bytes from the isolated M33 identity links.\n#[inline(never)]\npub(crate) fn read_bytes(input: &[u8]) -> Result<(&[u8], &[u8]), SequenceError> {\n    scale::sequence::decode_bytes(input)\n}\n")?;
    }
    for record in records.records.values() {
        package::registry_docs(
            package,
            &record.native.module,
            &format!("`{}`", record.native.name),
        )?;
        let module = package.module(&record.native.module)?;
        if module.locals.insert(record.native.name.clone()) == record.existing_native {
            return Err(RenderError::Malformed);
        }
        write_record(&mut module.items, record)?;
    }
    for output in &records.outputs {
        let record = records.records.get(&output.record).ok_or(RenderError::Malformed)?;
        let module = package.module(&output.module)?;
        if module.doc.is_empty() {
            module.doc = format!("The constant `{}`.", output.source);
        }
        let _: bool = module.locals.insert(String::from("decode"));
        write_native(&mut module.items, output, record)?;
    }
    Ok(())
}

/// Writes the shared C projections and the operations that publish them.
pub(crate) fn write_exports(package: &mut Package, records: &Records) -> Result<(), RenderError> {
    if records.len() == 0 {
        return Ok(());
    }
    let results = package.module(&[String::from(RESULTS)])?;
    results.doc = String::from("The C layouts and status mapping of decoded records.");
    results.items.text(
        "use c::status::Status;\nuse runtime_interface::results::DecodeError;\n\n\
         /// Maps an invalid borrowed result to the frozen C status.\n\
         pub(crate) const fn status(failure: DecodeError) -> Status {\n    match failure {\n        DecodeError::UnexpectedTrailingBytes",
    )?;
    if records.records.values().any(Record::has_values) {
        results
            .items
            .text(" | DecodeError::Fixed(_) | DecodeError::Text(_) | DecodeError::Items(_)")?;
    }
    if has_compact(records) {
        results.items.text(" | DecodeError::Compact(_)")?;
    }
    if records.records.values().any(Record::has_bytes) {
        results.items.text(" | DecodeError::Bytes(_)")?;
    }
    results.items.text(" => Status::RuntimeDecodeMalformed,\n    }\n}\n")?;
    for record in records.records.values() {
        let module = package.module(&record.foreign.module)?;
        module.doc = format!("The C layout of `{}`.", record.foreign.name);
        let _: bool = module.locals.insert(String::from("View"));
        projection::write(&mut module.items, record)?;
    }
    for output in &records.outputs {
        let record = records.records.get(&output.record).ok_or(RenderError::Malformed)?;
        let module = package.module(&output.module)?;
        if module.doc.is_empty() {
            module.doc = format!("The C decoder of `{}`.", output.source);
        }
        projection::write_export(&mut module.items, output, record)?;
    }
    Ok(())
}

/// Returns whether any admitted record reads a compact integer.
fn has_compact(records: &Records) -> bool {
    records
        .records
        .values()
        .any(|record| record.fields.iter().any(|(_, kind)| matches!(kind, Kind::CompactU32)))
}

/// Names the registry declaration of the result.
fn reference(root: Root, path: &ItemPath, name: &str) -> Reference {
    let mut reference = Reference { root, path: path.module.clone() };
    reference.path.push(String::from(name));
    reference
}

/// Names a result's native type.
fn native(root: Root, record: &Record) -> Reference {
    reference(root, &record.native, &record.native.name)
}

/// Names the error of a result decoder.
fn error(root: Root) -> Reference {
    Reference::new(root, &[RESULTS, "DecodeError"])
}

/// Declares the decoded registry type and its reader.
fn write_record(writer: &mut Source, record: &Record) -> Result<(), RenderError> {
    let name = &record.native.name;
    if !record.existing_native {
        write_declaration(writer, record)?;
    }
    writer.line(format_args!("impl<'input> {name}<'input> {{\n"))?;
    if !record.has_values() {
        return write_bytes_readers(writer, record);
    }
    writer.doc("    ", "///", "Decodes the whole record.")?;
    writer.text("    pub(crate) fn read(encoded: &'input [u8]) -> Result<Self, ")?;
    writer.name(error(Root::Local))?;
    writer.text("> {\n        let rest = encoded;\n")?;
    for (field, kind) in &record.fields {
        write_read(writer, field, kind)?;
    }
    writer.text("        if !rest.is_empty() { return Err(")?;
    writer.name(error(Root::Local))?;
    writer.text("::UnexpectedTrailingBytes); }\n        Ok(Self { ")?;
    for (field, _) in &record.fields {
        writer.line(format_args!("{field}: decoded_{field}, "))?;
    }
    writer.text("})\n    }\n}\n")
}

/// Shares the field readers of a byte record with enclosing event decoders.
fn write_bytes_readers(writer: &mut Source, record: &Record) -> Result<(), RenderError> {
    writer.doc("    ", "///", "Decodes the whole record.")?;
    writer.text("    pub(crate) fn read(encoded: &'input [u8]) -> Result<Self, ")?;
    writer.name(error(Root::Local))?;
    writer.text("> {\n        let (record, rest) = Self::read_prefix(encoded).map_err(")?;
    writer.name(error(Root::Local))?;
    writer.text("::Bytes)?;\n        if !rest.is_empty() { return Err(")?;
    writer.name(error(Root::Local))?;
    writer.text("::UnexpectedTrailingBytes) }\n        Ok(record)\n    }\n\n")?;
    writer.doc("    ", "///", "Reads one byte record from the start of the encoding.")?;
    writer.text(
        "    pub(crate) fn read_prefix(encoded: &'input [u8]) -> Result<(Self, &'input [u8]), ",
    )?;
    writer.name(Reference::new(Root::Scale, &["sequence", "SequenceError"]))?;
    writer.text("> {\n        let rest = encoded;\n")?;
    for (field, _) in &record.fields {
        let binding = decode::local_binding(field);
        writer.line(format_args!("        let ({binding}, rest) = "))?;
        writer.name(Reference::new(Root::Local, &[RESULTS, "read_bytes"]))?;
        writer.text("(rest)?;\n")?;
    }
    let fields: Vec<_> =
        record.fields.iter().map(|(field, _)| decode::field_initializer(field)).collect();
    writer.line(format_args!("        Ok((Self {{ {} }}, rest))\n    }}\n}}\n", fields.join(", ")))
}

/// Declares a result type that has no existing input declaration.
fn write_declaration(writer: &mut Source, record: &Record) -> Result<(), RenderError> {
    let name = &record.native.name;
    writer.doc("", "///", &format!("The decoded value of `{name}`."))?;
    writer.line(format_args!("#[derive(Debug, Clone, Copy)]\npub struct {name}<'input> {{\n"))?;
    for (field, kind) in &record.fields {
        writer.doc("    ", "///", &format!("The upstream `{field}` field."))?;
        writer.line(format_args!("    pub {field}: "))?;
        match kind {
            Kind::Scalar(scalar) => writer.text(layout::scalar_type(*scalar))?,
            Kind::CompactU32 => writer.text("u32")?,
            Kind::Text => writer.text("&'input str")?,
            Kind::Bytes(_) => writer.text("&'input [u8]")?,
            Kind::Items { module, tag: _ } => {
                writer
                    .name(Reference::new(Root::Local, &[sequence::SEQUENCE, module, "Cursor"]))?;
                writer.text("<'input>")?;
            }
        }
        writer.text(",\n")?;
    }
    writer.text("}\n\n")
}

/// Emits a call to the existing reader for one SCALE field.
fn write_read(writer: &mut Source, field: &str, kind: &Kind) -> Result<(), RenderError> {
    writer.line(format_args!("        let (decoded_{field}, rest) = "))?;
    let variant = match kind {
        Kind::Scalar(scalar) => {
            decode::write_scalar(writer, Root::Local, *scalar)?;
            "Fixed"
        }
        Kind::CompactU32 => {
            writer.name(Reference::new(Root::Scale, &["compact", "decode"]))?;
            writer.text("::<u32>")?;
            "Compact"
        }
        Kind::Text => {
            writer.name(Reference::new(Root::Scale, &["sequence", "decode_str"]))?;
            "Text"
        }
        Kind::Bytes(_) => {
            writer.name(Reference::new(Root::Local, &[RESULTS, "read_bytes"]))?;
            "Bytes"
        }
        Kind::Items { module, tag: _ } => {
            writer.name(Reference::new(Root::Local, &[sequence::SEQUENCE, module, "Cursor"]))?;
            writer.text("::read_prefix")?;
            "Items"
        }
    };
    writer.text("(rest).map_err(")?;
    writer.name(error(Root::Local))?;
    writer.line(format_args!("::{variant})?;\n"))
}

/// Writes a result operation, embedding its original bytes for a constant.
fn write_native(writer: &mut Source, output: &Output, record: &Record) -> Result<(), RenderError> {
    let argument = if let Some(bytes) = &output.embedded {
        writer.doc("", "///", "The original SCALE encoding from the metadata.")?;
        writer.line(format_args!("static ENCODED: [u8; {}] = [", bytes.len()))?;
        for byte in bytes {
            writer.line(format_args!("0x{byte:02X}, "))?;
        }
        writer.text("];\n\n")?;
        ""
    } else {
        "encoded: &[u8]"
    };
    writer.doc("", "///", &format!("Decodes `{}`.", output.source))?;
    writer.line(format_args!("pub fn decode({argument}) -> Result<"))?;
    writer.name(native(Root::Local, record))?;
    let lifetime = if output.embedded.is_some() { "'static" } else { "'_" };
    writer.line(format_args!("<{lifetime}>, "))?;
    writer.name(error(Root::Local))?;
    writer.text("> {\n    ")?;
    writer.name(native(Root::Local, record))?;
    let input = if output.embedded.is_some() { "&ENCODED" } else { "encoded" };
    writer.line(format_args!("::read({input})\n}}\n"))
}
