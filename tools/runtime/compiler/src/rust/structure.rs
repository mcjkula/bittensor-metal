//! The Rust text of a fixed layout: its `#[repr(C)]` struct, the assertions that pin it to its
//! C declaration, and the encoder that writes its SCALE form through the core's primitives.
use crate::header::layout::Scalar;
use crate::names::Case;
use crate::rust::import::{Reference, Root};
use crate::rust::layout::{self, Element, Layout, LayoutField, Layouts};
use crate::rust::source::{Module, Source};
use crate::rust::{RenderError, decode, naming};

/// The bytes of a call's prefix: its pallet index and its call index.
pub const PREFIX_BYTES: u32 = 2;

/// The module of the interface that declares the failures of checked layouts.
pub const CHECK: &str = "check";

/// The largest layout an encoder takes by value; a larger one is borrowed (FN-11).
pub(crate) const BY_VALUE_BYTES: u32 = 16;

/// The call a layout holds the arguments of: its two indices.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Prefix {
    /// The pallet's index in the runtime.
    pub pallet: u8,
    /// The call's index in its pallet.
    pub call: u8,
}

/// What a fixed layout encodes or decodes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Codec {
    /// A decoded layout has no encoder.
    Decode,
    /// The value's own SCALE encoding.
    Encode,
    /// The value's SCALE encoding and decoding.
    Both,
    /// The SCALE encodings of the components of a storage key.
    Key,
    /// The call's encoding after its prefix.
    Call(Prefix),
}

/// Returns the reference to the layout at `index`.
pub fn reference(layouts: &Layouts, index: usize) -> Result<Reference, RenderError> {
    let layout = layouts.get(index)?;
    let mut path = layout.path.module.clone();
    path.push(layout.path.name.clone());
    Ok(Reference { root: Root::Local, path })
}

/// Writes the name of the layout at `index` into `writer`, which is the source of the module
/// `current`: bare when the layout is declared there.
pub fn write_name(
    writer: &mut Source,
    current: &[String],
    layouts: &Layouts,
    index: usize,
) -> Result<(), RenderError> {
    let layout = layouts.get(index)?;
    if layout.path.module == current {
        return writer.text(&layout.path.name);
    }
    writer.name(reference(layouts, index)?)
}

/// Writes the items of the layout at `index` into `module`, the module it is declared in, with
/// the operations of `codec`.
pub fn write(
    module: &mut Module,
    layouts: &Layouts,
    index: usize,
    doc: &str,
    codec: Codec,
) -> Result<(), RenderError> {
    let layout = layouts.get(index)?;
    let current = layout.path.module.clone();
    let _: bool = module.locals.insert(layout.path.name.clone());
    let writer = &mut module.items;
    writer.doc("", "///", doc)?;
    writer.text("#[derive(Debug, Clone, Copy, PartialEq, Eq)]\n#[repr(C)]\n")?;
    writer.line(format_args!("pub struct {} {{\n", layout.path.name))?;
    for field in &layout.fields {
        writer.doc("    ", "///", &field_doc(field))?;
        if field.name.len() == 1 {
            writer.text(
                "    #[expect(clippy::min_ident_chars, reason = \"the scale-info field name\")]\n",
            )?;
        }
        writer.line(format_args!("    pub {}: ", field.name))?;
        field_type(writer, &current, layouts, field)?;
        writer.text(",\n")?;
    }
    writer.text("}\n\n")?;
    assertions(writer, layout)?;
    writer.line(format_args!("impl {} {{\n", layout.path.name))?;
    let prefix = match codec {
        Codec::Decode | Codec::Encode | Codec::Both | Codec::Key => None,
        Codec::Call(prefix) => Some(prefix),
    };
    constants(writer, layout, codec, prefix)?;
    if matches!(codec, Codec::Decode | Codec::Both) {
        decode::write_method(&mut module.items, layouts, layout)?;
    }
    if codec != Codec::Decode {
        encoder(module, layouts, layout, codec, prefix)?;
        if layout.checked {
            write_check_method(&mut module.items, layouts, layout)?;
        }
    }
    module.items.text("}\n\n")
}

/// Returns the doc comment of one field, from its upstream name and its scalar.
fn field_doc(field: &LayoutField) -> String {
    let held = match field.element {
        Element::Scalar(Scalar::Bool) => " A `bool`, held as its byte, which is 0 or 1.",
        Element::Scalar(Scalar::Char) => {
            " A `char`, held as its `u32`, which is a Unicode scalar value."
        }
        Element::Scalar(_) | Element::Layout(_) => "",
    };
    format!("The field `{}`, of type `{}`.{held}", field.source, field.ty)
}

/// Writes the Rust type of `field`, in the source of the module `current`.
fn field_type(
    writer: &mut Source,
    current: &[String],
    layouts: &Layouts,
    field: &LayoutField,
) -> Result<(), RenderError> {
    if field.len.is_some() {
        writer.text("[")?;
    }
    match field.element {
        Element::Scalar(scalar) => writer.text(layout::scalar_type(scalar))?,
        Element::Layout(index) => write_name(writer, current, layouts, index)?,
    }
    if field.len.is_some() {
        writer.line(format_args!("; Self::{}]", length_name(field)?))?;
    }
    Ok(())
}

/// Returns the name of the constant that holds the length of the array `field`.
fn length_name(field: &LayoutField) -> Result<String, RenderError> {
    let suffix = match field.element {
        Element::Scalar(Scalar::U8 | Scalar::Bool) => "BYTES",
        Element::Scalar(_) | Element::Layout(_) => "LEN",
    };
    let name = format!("{}_{suffix}", naming::spell(field.name.as_bytes(), Case::Upper)?);
    if name == "ENCODED_BYTES" {
        return Err(RenderError::ImportCollision);
    }
    Ok(name)
}

/// Writes the assertions of the size and alignment of `layout` against its C declaration.
fn assertions(writer: &mut Source, layout: &Layout) -> Result<(), RenderError> {
    let name = &layout.path.name;
    let c_name = if layout.c_name.is_empty() {
        format!("the C struct of {}", layout.source)
    } else {
        format!("`{}`", layout.c_name)
    };
    writer.line(format_args!(
        "const _: () = assert!(size_of::<{name}>() == {}, \"{c_name} is {} bytes\");\n",
        layout.size, layout.size
    ))?;
    writer.line(format_args!(
        "const _: () = assert!(align_of::<{name}>() == {}, \"{c_name} is aligned to {}\");\n\n",
        layout.align, layout.align
    ))
}

/// Writes the associated constants of `layout`: the bytes of its encoding and the length of
/// each array field.
fn constants(
    writer: &mut Source,
    layout: &Layout,
    codec: Codec,
    prefix: Option<Prefix>,
) -> Result<(), RenderError> {
    let visibility = if codec == Codec::Key { "" } else { "pub " };
    match prefix {
        None => {
            writer.doc("    ", "///", "The bytes of the SCALE encoding.")?;
            writer.line(format_args!(
                "    {visibility}const ENCODED_BYTES: usize = {};\n\n",
                layout.encoded_bytes
            ))?;
        }
        Some(_) => {
            let bytes =
                layout.encoded_bytes.checked_add(PREFIX_BYTES).ok_or(RenderError::SizeOverflow)?;
            writer.doc(
                "    ",
                "///",
                "The bytes of the encoded call: the pallet index, the call index and the arguments.",
            )?;
            writer.line(format_args!("    pub const ENCODED_BYTES: usize = {bytes};\n\n"))?;
        }
    }
    for field in &layout.fields {
        let Some(len) = field.len else { continue };
        writer.doc("    ", "///", &format!("The elements of the field `{}`.", field.source))?;
        writer.line(format_args!("    pub const {}: usize = {len};\n\n", length_name(field)?))?;
    }
    Ok(())
}

/// Writes the checks of the `bool` and `char` fields of `layout`, which come before any byte
/// is written.
fn checks(writer: &mut Source, layouts: &Layouts, layout: &Layout) -> Result<(), RenderError> {
    for field in &layout.fields {
        let name = &field.name;
        let variant = match (&field.element, field.len) {
            (Element::Scalar(Scalar::Bool), None) => {
                writer.text("        if ")?;
                writer.name(primitive_module())?;
                writer.line(format_args!("::bool_from_byte(self.{name}).is_none() {{\n"))?;
                "Bool"
            }
            (Element::Scalar(Scalar::Bool), Some(_)) => {
                writer.line(format_args!("        if self.{name}.iter().any(|&byte| "))?;
                writer.name(primitive_module())?;
                writer.text("::bool_from_byte(byte).is_none()) {\n")?;
                "Bool"
            }
            (Element::Scalar(Scalar::Char), None) => {
                writer
                    .line(format_args!("        if char::from_u32(self.{name}).is_none() {{\n"))?;
                "Char"
            }
            (Element::Scalar(Scalar::Char), Some(_)) => {
                writer.line(format_args!(
                    "        if self.{name}.iter().any(|&code| char::from_u32(code).is_none()) {{\n"
                ))?;
                "Char"
            }
            (Element::Layout(index), None) if layouts.get(*index)?.checked => {
                writer.line(format_args!("        let _ = self.{name}.check()?;\n"))?;
                continue;
            }
            (Element::Layout(index), Some(_)) if layouts.get(*index)?.checked => {
                let nested = layouts.get(*index)?;
                let borrow = if nested.size <= BY_VALUE_BYTES { "" } else { "&" };
                writer.line(format_args!(
                    "        for element in {borrow}self.{name} {{\n            let _ = element.check()?;\n        }}\n"
                ))?;
                continue;
            }
            (Element::Scalar(_) | Element::Layout(_), _) => continue,
        };
        writer.text("            return Err(")?;
        writer.name(checked_error())?;
        writer.line(format_args!("::{variant});\n        }}\n"))?;
    }
    Ok(())
}

/// Returns the reference to the core's module of fixed-width primitives.
fn primitive_module() -> Reference {
    Reference::new(Root::Scale, &["primitive"])
}

/// Writes the method that encodes `layout`, after its call prefix when it has one.
fn encoder(
    module: &mut Module,
    layouts: &Layouts,
    layout: &Layout,
    codec: Codec,
    prefix: Option<Prefix>,
) -> Result<(), RenderError> {
    let writer = &mut module.items;
    write_encoder_doc(writer, prefix)?;
    let declaration =
        if codec == Codec::Key { "fn encode_parts_into" } else { "pub fn encode_into" };
    if layout.size <= BY_VALUE_BYTES {
        writer.line(format_args!(
            "    {declaration}(self, output: &mut [u8]) -> Result<&mut [u8], "
        ))?;
    } else {
        writer.line(format_args!("    {declaration}<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], "))?;
    }
    writer.name(encode_error(layout))?;
    writer.text("> {\n")?;
    let too_small = too_small(layout)?;
    if layout.checked {
        writer.text("        let _ = self.check()?;\n")?;
    }
    writer.text("        if output.len() < Self::ENCODED_BYTES {\n            return Err(")?;
    writer.append(&too_small)?;
    writer.text(");\n        }\n        let mut rest = output;\n")?;
    if prefix.is_some() {
        split(writer, "prefix", &too_small)?;
        writer.text(
            "        *prefix_wire = [PALLET_INDEX, CALL_INDEX];\n        rest = after_prefix;\n",
        )?;
    }
    let mut uses_primitive = false;
    for field in &layout.fields {
        uses_primitive |= write_field(writer, layouts, layout, field, &too_small)?;
    }
    writer.text("        Ok(rest)\n    }\n")?;
    if uses_primitive {
        let primitive = Reference::new(Root::Scale, &["primitive", "Primitive"]);
        let _: bool = module.traits.insert(primitive);
    }
    Ok(())
}

/// Writes the domain check helper for a layout that holds a `bool`, a `char`, or a nested
/// checked layout.
fn write_check_method(
    writer: &mut Source,
    layouts: &Layouts,
    layout: &Layout,
) -> Result<(), RenderError> {
    writer.text("\n    /// Validates every `bool` and `char` field of this layout.\n")?;
    if layout.size <= BY_VALUE_BYTES {
        writer.text("    pub(crate) fn check(self) -> Result<Self, ")?;
    } else {
        writer.text("    pub(crate) fn check(&self) -> Result<&Self, ")?;
    }
    writer.name(checked_error())?;
    writer.text("> {\n")?;
    checks(writer, layouts, layout)?;
    writer.text("        Ok(self)\n    }\n")
}

/// Writes the encoder documentation.
fn write_encoder_doc(writer: &mut Source, prefix: Option<Prefix>) -> Result<(), RenderError> {
    let summary = match prefix {
        None => {
            "Writes the SCALE encoding to the front of `output`, and returns the rest of `output`."
        }
        Some(_) => {
            "Writes the encoded call to the front of `output`, and returns the rest of `output`."
        }
    };
    writer.doc("    ", "///", &format!("{summary}\n\nNothing is written on failure."))
}

/// Returns the reference to the error of the core's encoders.
fn scale_error() -> Reference {
    Reference::new(Root::Scale, &["output", "EncodeError"])
}

/// Returns the reference to the error of a checked layout's encoder.
fn checked_error() -> Reference {
    Reference::new(Root::Local, &[CHECK, "CheckedEncodeError"])
}

/// Returns the error the encoder of `layout` fails with.
fn encode_error(layout: &Layout) -> Reference {
    if layout.checked { checked_error() } else { scale_error() }
}

/// Returns the error of a short output of the encoder of `layout`.
fn too_small(layout: &Layout) -> Result<Source, RenderError> {
    let mut text = Source::EMPTY;
    if layout.checked {
        text.name(checked_error())?;
        text.text("::Output(")?;
        text.name(scale_error())?;
        text.text("::OutputTooSmall)")?;
    } else {
        text.name(scale_error())?;
        text.text("::OutputTooSmall")?;
    }
    Ok(text)
}

/// Writes the split of the wire form of `name` off the front of `rest`, at `indent`.
fn split_at(
    writer: &mut Source,
    indent: &str,
    name: &str,
    too_small: &Source,
) -> Result<(), RenderError> {
    writer.line(format_args!(
        "{indent}let ({name}_wire, after_{name}) = rest.split_first_chunk_mut().ok_or("
    ))?;
    writer.append(too_small)?;
    writer.text(")?;\n")
}

/// Writes the split of the wire form of `name` off the front of `rest`.
fn split(writer: &mut Source, name: &str, too_small: &Source) -> Result<(), RenderError> {
    split_at(writer, "        ", name, too_small)
}

/// Writes the encoding of one field of `layout`, and returns whether it calls a method of
/// `Primitive`.
fn write_field(
    writer: &mut Source,
    layouts: &Layouts,
    layout: &Layout,
    field: &LayoutField,
    too_small: &Source,
) -> Result<bool, RenderError> {
    let name = &field.name;
    match (&field.element, field.len) {
        (Element::Scalar(Scalar::U8), Some(_)) => {
            split(writer, name, too_small)?;
            writer.line(format_args!(
                "        *{name}_wire = self.{name};\n        rest = after_{name};\n"
            ))?;
            Ok(false)
        }
        (Element::Scalar(_), None) => {
            split(writer, name, too_small)?;
            writer.line(format_args!(
                "        *{name}_wire = self.{name}.to_wire();\n        rest = after_{name};\n"
            ))?;
            Ok(true)
        }
        (Element::Scalar(_), Some(_)) => {
            writer.line(format_args!("        for element in self.{name} {{\n"))?;
            split_at(writer, "            ", "element", too_small)?;
            writer.text(
                "            *element_wire = element.to_wire();\n            rest = after_element;\n        }\n",
            )?;
            Ok(true)
        }
        (Element::Layout(index), len) => {
            let nested = layouts.get(*index)?;
            let call = if len.is_some() {
                let iterated = if nested.size <= BY_VALUE_BYTES { "" } else { "&" };
                writer
                    .line(format_args!("        for element in {iterated}self.{name} {{\n    "))?;
                String::from("element")
            } else {
                format!("self.{name}")
            };
            writer.line(format_args!("        rest = {call}.encode_into(rest)"))?;
            if layout.checked && !nested.checked {
                writer.text(".map_err(")?;
                writer.name(checked_error())?;
                writer.text("::Output)")?;
            }
            writer.text("?;\n")?;
            if len.is_some() {
                writer.text("        }\n")?;
            }
            Ok(false)
        }
    }
}
