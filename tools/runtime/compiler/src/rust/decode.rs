//! Rust decoders of the fixed layouts read by sequence cursors.

use metadata::depth::Depth;

use crate::header::layout::Scalar;
use crate::rust::decode::value::OutputKind;
use crate::rust::import::{Reference, Root};
use crate::rust::layout::{self, Element, Layout, LayoutField, Layouts};
use crate::rust::sequence::output::Outputs;
use crate::rust::source::{Package, Source};
use crate::rust::{self, Interface, RenderError, structure};

pub mod borrowed;
pub mod export;
pub(crate) mod optional;
pub mod owned;
pub(crate) mod padding;
pub mod record;
mod text;
pub mod value;
pub mod variant;

/// The support module of the generated fixed decoders.
const FIXED: &str = "fixed";

/// Writes the support shared by the fixed decoders.
pub fn write_support(
    package: &mut Package,
    interface: &Interface,
    decoded: &[bool],
) -> Result<(), RenderError> {
    let layouts = &interface.layouts;
    let outputs = &interface.fixed_outputs;
    let sequences = interface.sequence_outputs.as_ref();
    let module = package.module(&[String::from(FIXED)])?;
    module.doc = String::from("The decoding errors and SCALE operations of fixed layouts.");
    module.items.text(text::FIXED)?;
    // reason: the reachability table has one entry per layout.
    if sequences.is_some_and(Outputs::reads_array)
        || layouts.items().iter().zip(decoded).any(|(layout, reached)| {
            *reached && layout.fields.iter().any(|field| field.len.is_some())
        })
    {
        module.items.text(text::ARRAY)?;
    }
    let tagged = !interface.fieldless_outputs.is_empty()
        || !interface.events.is_empty()
        || !interface.nested_results.is_empty();
    let owned_records =
        interface.compact_records.needs_decode() || interface.owned_records.len() != 0;
    if owned_records || tagged || outputs.iter().any(|output| *output.kind() != OutputKind::Unit) {
        module.items.text(text::COMPLETE)?;
    }
    if outputs.iter().any(|output| *output.kind() == OutputKind::Unit) {
        module.items.text(text::UNIT)?;
    }
    Ok(())
}

/// Writes the decoder of `layout` within its implementation.
pub fn write_method(
    writer: &mut Source,
    layouts: &Layouts,
    layout: &Layout,
) -> Result<(), RenderError> {
    writer.doc(
        "    ",
        "///",
        "Decodes this value from the front of `input`, returning the remaining bytes.",
    )?;
    writer.text("    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), ")?;
    writer.name(error(Root::Local))?;
    writer.text("> {\n        let rest = input;\n")?;
    for field in &layout.fields {
        write_field(writer, layouts, layout, field)?;
    }
    writer.text("        Ok((Self { ")?;
    for field in &layout.fields {
        let name = &field.name;
        let binding = binding(name);
        if binding == *name {
            writer.line(format_args!("{name}, "))?;
        } else {
            writer.line(format_args!("{name}: {binding}, "))?;
        }
    }
    writer.text("}, rest))\n    }\n")
}

/// Writes a read of one field of `layout` from the remaining input.
fn write_field(
    writer: &mut Source,
    layouts: &Layouts,
    layout: &Layout,
    field: &LayoutField,
) -> Result<(), RenderError> {
    let name = &field.name;
    let binding =
        if name.len() == 1 || name == "rest" { format!("decoded_{name}") } else { name.clone() };
    writer.line(format_args!("        let ({binding}, rest) = "))?;
    match field.len {
        None => {
            write_reader(writer, layouts, &layout.path.module, &field.element)?;
            writer.text("(rest)?;\n")
        }
        Some(len) => {
            writer.name(Reference::new(Root::Local, &[FIXED, "array"]))?;
            writer.text("(rest, ")?;
            write_reader(writer, layouts, &layout.path.module, &field.element)?;
            writer.text(", [")?;
            write_empty(
                writer,
                layouts,
                &layout.path.module,
                &field.element,
                Depth::ROOT,
                Root::Local,
            )?;
            writer.line(format_args!("; {len}])?;\n"))
        }
    }
}

/// Returns the local name of a decoded field.
fn binding(name: &str) -> String {
    if name.len() == 1 || name == "rest" { format!("decoded_{name}") } else { String::from(name) }
}

/// Writes an expression naming the reader of `element`, within `current`.
fn write_reader(
    writer: &mut Source,
    layouts: &Layouts,
    current: &[String],
    element: &Element,
) -> Result<(), RenderError> {
    match *element {
        Element::Layout(index) => {
            structure::write_name(writer, current, layouts, index)?;
            writer.text("::decode")
        }
        Element::Scalar(scalar) => write_scalar(writer, Root::Local, scalar),
    }
}

/// Writes the reader of a `scalar`, from the package `root`.
pub fn write_scalar(writer: &mut Source, root: Root, scalar: Scalar) -> Result<(), RenderError> {
    match scalar {
        Scalar::Bool => writer.name(Reference::new(root, &[FIXED, "boolean"])),
        Scalar::Char => writer.name(Reference::new(root, &[FIXED, "character"])),
        Scalar::U8
        | Scalar::U16
        | Scalar::U32
        | Scalar::U64
        | Scalar::I8
        | Scalar::I16
        | Scalar::I32
        | Scalar::I64 => {
            writer.name(Reference::new(root, &[FIXED, "scalar"]))?;
            writer.line(format_args!("::<{}>", layout::scalar_type(scalar)))
        }
    }
}

/// Returns the decoding error named from `root`.
pub fn error(root: Root) -> Reference {
    Reference::new(root, &[FIXED, "DecodeError"])
}

/// Writes the initial value of a fixed array element, all of whose fields are replaced by
/// decoding.
fn write_empty(
    writer: &mut Source,
    layouts: &Layouts,
    current: &[String],
    element: &Element,
    depth: Depth,
    root: Root,
) -> Result<(), RenderError> {
    let Element::Layout(index) = *element else { return writer.text("0") };
    let layout = layouts.get(index)?;
    if root == Root::Interface {
        writer.name(rust::export::interface(structure::reference(layouts, index)?))?;
    } else {
        structure::write_name(writer, current, layouts, index)?;
    }
    writer.text(" { ")?;
    let below = depth.descend().map_err(rust::too_deep)?;
    for field in &layout.fields {
        writer.line(format_args!("{}: ", field.name))?;
        if field.len.is_some() {
            writer.text("[")?;
        }
        write_empty(writer, layouts, current, &field.element, below, root)?;
        if let Some(len) = field.len {
            writer.line(format_args!("; {len}]"))?;
        }
        writer.text(", ")?;
    }
    writer.text("}")
}
