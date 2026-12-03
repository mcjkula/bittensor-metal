//! The Rust text of the calls whose encoding has a fixed size: the indices of each, the encoder
//! of a call without arguments, and the C export that encodes it.
use crate::rust::import::{Reference, Root};
use crate::rust::layout::Layouts;
use crate::rust::operation::Call;
use crate::rust::source::{Package, Source};
use crate::rust::{RenderError, export, structure};

/// Writes the interface items of `call` that its arguments' layout does not hold into
/// `package`: its indices, and the encoder of a call without arguments.
pub fn write_interface(package: &mut Package, call: &Call) -> Result<(), RenderError> {
    write_indices(package, &call.module, &call.source, &call.pallet, call.indices)?;
    let module = package.module(&call.module)?;
    let writer = &mut module.items;
    if call.arguments.is_some() {
        return Ok(());
    }
    let _: bool = module.locals.insert(String::from("ENCODED_BYTES"));
    writer.doc("", "///", "The bytes of the encoded call: the pallet index and the call index.")?;
    writer
        .line(format_args!("pub const ENCODED_BYTES: usize = {};\n\n", structure::PREFIX_BYTES))?;
    writer.doc(
        "",
        "///",
        "Writes the encoded call, which takes no argument, to the front of `output`, and returns the rest of `output`.",
    )?;
    let error = scale_error();
    writer.text("pub fn encode_into(output: &mut [u8]) -> Result<&mut [u8], ")?;
    writer.name(error.clone())?;
    writer.text("> {\n    let (prefix_wire, rest) = output.split_first_chunk_mut().ok_or(")?;
    writer.name(error)?;
    writer.text(
        "::OutputTooSmall)?;\n    *prefix_wire = [PALLET_INDEX, CALL_INDEX];\n    Ok(rest)\n}\n",
    )
}

/// Writes the module of the call `source` of the pallet `pallet` at `path` into `package`, with
/// its indices.
pub fn write_indices(
    package: &mut Package,
    path: &[String],
    source: &str,
    pallet: &str,
    indices: [u8; 2],
) -> Result<(), RenderError> {
    let module = package.module(path)?;
    module.doc = format!("The call `{source}`.");
    for local in ["PALLET_INDEX", "CALL_INDEX"] {
        let _: bool = module.locals.insert(String::from(local));
    }
    let [pallet_index, index] = indices;
    let writer = &mut module.items;
    writer.doc("", "///", &format!("The index of the pallet `{pallet}` in the runtime."))?;
    writer.line(format_args!("pub const PALLET_INDEX: u8 = {pallet_index};\n\n"))?;
    writer.doc("", "///", &format!("The index of the call `{source}` in its pallet."))?;
    writer.line(format_args!("pub const CALL_INDEX: u8 = {index};\n\n"))
}

/// Writes the C module of `call` into `package`.
pub fn write_export(
    package: &mut Package,
    layouts: &Layouts,
    call: &Call,
) -> Result<(), RenderError> {
    let module = package.module(&call.module)?;
    module.doc = format!("The C export of the call `{}`.", call.source);
    let _: bool = module.locals.insert(call.c_function.clone());
    let writer = &mut module.items;
    let mut module_path = call.module.clone();
    let mut bytes = Source::EMPTY;
    let mut arguments = Source::EMPTY;
    if call.arguments.is_some() {
        module_path.push(String::from("Arguments"));
        arguments.name(Reference { root: Root::Interface, path: module_path })?;
        bytes.append(&arguments)?;
        bytes.text("::ENCODED_BYTES")?;
    } else {
        module_path.push(String::from("ENCODED_BYTES"));
        bytes.name(Reference { root: Root::Interface, path: module_path })?;
    }
    let mut out_type = Source::EMPTY;
    out_type.text("[u8; ")?;
    out_type.append(&bytes)?;
    out_type.text("]")?;
    signature(writer, call, &arguments, &out_type)?;
    export::write_safety(
        writer,
        &[" the caller guarantees the pointers under the function contract."],
    )?;
    writer.text("    ")?;
    writer.name(Reference::new(Root::Local, &["status", "from_result"]))?;
    if call.arguments.is_some() {
        writer.text("(unsafe { encode_call(arguments, output) })\n}\n\n")?;
    } else {
        writer.text("(unsafe { encode_call(output) })\n}\n\n")?;
    }
    write_encode_helper(writer, layouts, call, &arguments, &out_type, &bytes)
}

/// Writes the private admission and encoding helper of a fixed-size call export.
fn write_encode_helper(
    writer: &mut Source,
    layouts: &Layouts,
    call: &Call,
    arguments: &Source,
    out_type: &Source,
    bytes: &Source,
) -> Result<(), RenderError> {
    let checked = match call.arguments {
        Some(index) => layouts.get(index)?.checked,
        None => false,
    };
    writer.doc(
        "",
        "///",
        "Admits the pointers and writes the encoded call.\n\n# Safety\n\nThe caller guarantees the pointers under the export contract.",
    )?;
    writer.text("unsafe fn encode_call(\n")?;
    if call.arguments.is_some() {
        writer.text("    arguments: ")?;
        export::write_pointer(writer, arguments)?;
        writer.text(",\n")?;
    }
    writer.text("    output: ")?;
    export::write_pointer(writer, out_type)?;
    writer.text(",\n) -> Result<(), ")?;
    writer.name(export::status())?;
    writer.text("> {\n")?;
    if call.arguments.is_some() {
        export::write_aligned_admission(writer, "arguments")?;
    }
    export::write_admission(writer, "output")?;
    if call.arguments.is_some() {
        writer.text("    let _ = ")?;
        writer.name(Reference::new(Root::CInterface, &["range", "SingleCheck"]))?;
        writer.text("::new(")?;
        writer.name(Reference::new(Root::CInterface, &["range", "Extent"]))?;
        writer.text("::pointee(Some(output)))\n        .and_then(|check| check.without(Extent::pointee(Some(arguments))))\n        .map_err(")?;
        writer.name(export::status())?;
        writer.text("::ranges)?;\n")?;
        export::write_safety(
            writer,
            &[" the pointer is admitted, and the caller guarantees the read."],
        )?;
        writer.text("    let arguments = unsafe { arguments.as_ref() };\n")?;
    }
    if checked {
        write_checked_body(writer, call, bytes)
    } else {
        write_unchecked_body(writer, call)
    }
}

/// Writes the checked encoding body of a fixed-size call export, staging on the stack before
/// publishing to caller memory.
fn write_checked_body(writer: &mut Source, call: &Call, bytes: &Source) -> Result<(), RenderError> {
    writer.text("    let mut staged = [0; ")?;
    writer.append(bytes)?;
    writer.text("];\n    match ")?;
    write_encode(writer, call, "&mut staged")?;
    writer.text(" {\n        Ok(_) => {\n")?;
    export::write_safety(
        writer,
        &[
            " the pointer is admitted and separated from every input, the caller guarantees",
            " the write, and a byte array needs no alignment.",
        ],
    )?;
    writer.text(
        "            unsafe { output.write_unaligned(staged) };\n            Ok(())\n        }\n",
    )?;
    checked_outcomes(writer)?;
    writer.text("    }\n}\n")
}

/// Writes the unchecked encoding body of a fixed-size call export, zeroing caller memory before
/// forming `&mut`.
fn write_unchecked_body(writer: &mut Source, call: &Call) -> Result<(), RenderError> {
    export::write_safety(
        writer,
        &[
            " the pointer is admitted and separated from every input, the caller guarantees",
            " the write, and zeroing initializes caller storage before forming `&mut`.",
        ],
    )?;
    writer.text("    unsafe { output.as_ptr().write_bytes(0, 1) };\n")?;
    export::write_safety(
        writer,
        &[" the byte array is now initialized and exclusively lent for the call."],
    )?;
    writer.text("    let target = unsafe { &mut *output.as_ptr() };\n    match ")?;
    write_encode(writer, call, "target")?;
    writer.text(" {\n        Ok(_) => Ok(()),\n        Err(")?;
    writer.name(scale_error())?;
    writer.text("::OutputTooSmall) => Err(Status::OutputTooSmall),\n    }\n}\n")
}

/// Writes the `encode_into` invocation for `call` targeting `target`.
fn write_encode(writer: &mut Source, call: &Call, target: &str) -> Result<(), RenderError> {
    if call.arguments.is_some() {
        writer.text("arguments.encode_into(")?;
    } else {
        let mut encoder = call.module.clone();
        encoder.push(String::from("encode_into"));
        writer.name(Reference { root: Root::Interface, path: encoder })?;
        writer.text("(")?;
    }
    writer.text(target)?;
    writer.text(")")
}

/// Writes the doc comment and the signature of the export of `call`.
fn signature(
    writer: &mut Source,
    call: &Call,
    arguments: &Source,
    out_type: &Source,
) -> Result<(), RenderError> {
    let safety = if call.arguments.is_some() {
        "`arguments`, when not null, is valid for a read of one [`Arguments`]; `output`, when not null, is valid for a write of [`Arguments::ENCODED_BYTES`] bytes."
    } else {
        "`output`, when not null, is valid for a write of the encoded call's bytes."
    };
    writer.doc(
        "",
        "///",
        &format!("Writes the encoded call `{}` to `output`.\n\n# Safety\n\n{safety}", call.source),
    )?;
    writer.line(format_args!(
        "#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {}(\n",
        call.c_function
    ))?;
    if call.arguments.is_some() {
        writer.text("    arguments: ")?;
        export::write_pointer(writer, arguments)?;
        writer.text(",\n")?;
    }
    writer.text("    output: ")?;
    export::write_pointer(writer, out_type)?;
    writer.text(",\n) -> ")?;
    writer.name(export::status())?;
    writer.text(" {\n")
}

/// Returns the reference to the error of the core's encoders.
fn scale_error() -> Reference {
    Reference::new(Root::Scale, &["output", "EncodeError"])
}

/// Writes the arms that turn the failures of a checked encoder into statuses.
fn checked_outcomes(writer: &mut Source) -> Result<(), RenderError> {
    let checked_error = Reference::new(Root::Interface, &["check", "CheckedEncodeError"]);
    writer.text("        Err(")?;
    writer.name(checked_error.clone())?;
    writer.text("::Bool | ")?;
    writer.name(checked_error.clone())?;
    writer.text("::Char) => Err(Status::RuntimeEncodeMismatch),\n        Err(")?;
    writer.name(checked_error)?;
    writer.text("::Output(")?;
    writer.name(scale_error())?;
    writer.text("::OutputTooSmall)) => Err(Status::OutputTooSmall),\n")
}
