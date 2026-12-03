//! Optional results with a fixed numeric field or byte array.

use metadata::depth::Depth;
use metadata::registry::{TypeDef, TypeId};

use crate::header::Target;
use crate::header::layout::{FieldType, Scalar, Struct};
use crate::model::Model;
use crate::rust::decode::{self, padding};
use crate::rust::import::{Reference, Root};
use crate::rust::layout::{self, Element, Layouts};
use crate::rust::source::{Package, Source};
use crate::rust::{RenderError, export, package, structure};

/// Returns the fixed payload of a two-tag option.
pub(crate) fn element(
    model: &Model<'_>,
    target: &Target<'_>,
    layouts: &Layouts,
    id: TypeId,
    c_name: &str,
) -> Result<Option<Element>, RenderError> {
    let Some(payload_id) = payload(model, id)? else { return Ok(None) };
    let child = model.require(payload_id).map_err(RenderError::Model)?;
    let Some(carrier) = c_payload(&target.view_types, c_name) else { return Ok(None) };
    let payload_name = match carrier {
        FieldType::Named(name) => name,
        FieldType::Scalar(scalar @ (Scalar::U32 | Scalar::U64)) if matches!(child.source.type_def, TypeDef::Primitive(primitive) if Scalar::of(primitive) == Some(*scalar)) =>
        {
            return Ok(Some(Element::Scalar(*scalar)));
        }
        FieldType::Fields(_)
        | FieldType::Pointer { target: _, many: _ }
        | FieldType::Scalar(_)
        | FieldType::Size
        | FieldType::Slice
        | FieldType::UnionFields(_) => return Ok(None),
    };
    let Some(index) = fixed_layout(layouts, payload_name, child.fixed_size)? else {
        return Ok(None);
    };
    Ok(Some(Element::Layout(index)))
}

/// Matches a fixed record under the present tag of an option.
pub(crate) fn fixed_payload(
    model: &Model<'_>,
    views: &[Struct],
    layouts: &Layouts,
    id: TypeId,
    c_name: &str,
) -> Result<Option<usize>, RenderError> {
    let Some(FieldType::Named(name)) = c_payload(views, c_name) else { return Ok(None) };
    let Some(payload_id) = payload(model, id)? else { return Ok(None) };
    let child = model.require(payload_id).map_err(RenderError::Model)?;
    fixed_layout(layouts, name, child.fixed_size)
}

/// Returns the C field stored by the present tag.
pub(crate) fn c_payload<'views>(
    views: &'views [Struct],
    c_name: &str,
) -> Option<&'views FieldType> {
    let view = views.iter().find(|view| view.name == c_name)?;
    let [kind, value] = view.fields.as_slice() else { return None };
    let FieldType::UnionFields(alternatives) = &value.ty else { return None };
    let [alternative] = alternatives.as_slice() else { return None };
    let FieldType::Fields(fields) = &alternative.ty else { return None };
    let [payload] = fields.as_slice() else { return None };
    if kind.ty != FieldType::Scalar(Scalar::U8)
        || [kind, value, alternative, payload].iter().any(|part| part.array_len.is_some())
    {
        return None;
    }
    Some(&payload.ty)
}

/// Returns a known C layout whose encoded byte count matches the option field.
fn fixed_layout(
    layouts: &Layouts,
    name: &str,
    bytes: Option<u32>,
) -> Result<Option<usize>, RenderError> {
    let Some(index) = layouts.index(name) else { return Ok(None) };
    let layout = layouts.get(index)?;
    let fixed = bytes == Some(layout.encoded_bytes);
    Ok(if fixed { Some(index) } else { None })
}

/// Returns whether the C result is an option of the empty tuple with only its tag.
pub(crate) fn unit(
    model: &Model<'_>,
    target: &Target<'_>,
    id: TypeId,
    c_name: &str,
) -> Result<bool, RenderError> {
    let Some(view) = target.view_types.iter().find(|view| view.name == c_name) else {
        return Ok(false);
    };
    let [kind] = view.fields.as_slice() else { return Ok(false) };
    if kind.name != "kind" || kind.ty != FieldType::Scalar(Scalar::U8) || kind.array_len.is_some() {
        return Ok(false);
    }
    let Some(payload_id) = payload(model, id)? else { return Ok(false) };
    let child = model.require(payload_id).map_err(RenderError::Model)?;
    Ok(matches!(child.source.type_def, TypeDef::Tuple(items) if items.is_empty()))
}

/// Returns the unnamed payload of the SCALE option.
pub(crate) fn payload(model: &Model<'_>, id: TypeId) -> Result<Option<TypeId>, RenderError> {
    let ty = model.require(id).map_err(RenderError::Model)?;
    let TypeDef::Variant(variants) = ty.source.type_def else { return Ok(None) };
    if variants.len() != 2 {
        return Ok(None);
    }
    let none = variants.by_index(0).map_err(|_fault| RenderError::Malformed)?;
    let some = variants.by_index(1).map_err(|_fault| RenderError::Malformed)?;
    let (Some(none), Some(some)) = (none, some) else { return Ok(None) };
    let none_matches = none.name == b"None" && none.fields.is_empty();
    let some_matches = some.name == b"Some" && some.fields.len() == 1;
    if !(none_matches && some_matches) {
        return Ok(None);
    }
    let field = some
        .fields
        .iter()
        .next()
        .ok_or(RenderError::Malformed)?
        .map_err(|_fault| RenderError::Malformed)?;
    if field.name.is_some() {
        return Ok(None);
    }
    Ok(Some(field.ty))
}

/// Returns the Rust name of the C carrier in the registry module of the payload.
pub(crate) fn mirror(layouts: &Layouts, element: &Element) -> Result<Reference, RenderError> {
    let index = match *element {
        Element::Scalar(scalar) => return Ok(scalar_mirror(scalar)),
        Element::Layout(index) => index,
    };
    let layout = layouts.get(index)?;
    let mut path = layout.path.module.clone();
    path.push(format!("Optional{}", layout.path.name));
    Ok(Reference { root: Root::Local, path })
}

/// Returns the whole-input optional reader in the payload's module.
pub(crate) fn reader(layouts: &Layouts, index: usize) -> Result<Reference, RenderError> {
    reader_name(layouts, index, "decode_optional")
}

/// Returns the prefix optional reader in the payload's module.
pub(crate) fn prefix(layouts: &Layouts, index: usize) -> Result<Reference, RenderError> {
    reader_name(layouts, index, "read_optional")
}

/// Names an optional reader in the module of its payload.
fn reader_name(layouts: &Layouts, index: usize, name: &str) -> Result<Reference, RenderError> {
    let mut path = layouts.get(index)?.path.module.clone();
    path.push(String::from(name));
    Ok(Reference { root: Root::Local, path })
}

/// Writes the optional reader once per payload layout.
pub(crate) fn write_native(
    package: &mut Package,
    layouts: &Layouts,
    index: usize,
) -> Result<(), RenderError> {
    let layout = layouts.get(index)?;
    let module = package.module(&layout.path.module)?;
    if !module.locals.insert(String::from("decode_optional")) {
        return Ok(());
    }
    let writer = &mut module.items;
    let name = &layout.path.name;
    writer.doc("", "///", "Decodes the whole SCALE option of this record.")?;
    writer.line(format_args!(
        "pub(crate) fn decode_optional(input: &[u8]) -> Result<Option<{name}>, "
    ))?;
    writer.name(decode::error(Root::Local))?;
    writer.text("> {\n    ")?;
    let mut reader = Source::EMPTY;
    reader.line(format_args!("{name}::decode"))?;
    write_whole(writer, Some(&reader))
}

/// Writes the complete-input option decoder using the payload's prefix reader.
pub(crate) fn write_whole(writer: &mut Source, reader: Option<&Source>) -> Result<(), RenderError> {
    writer.name(Reference::new(Root::Local, &["fixed", "complete"]))?;
    writer.text("(input, |input| {\n")?;
    write_read(writer, reader, "        ")?;
    writer.text("    })\n}\n\n")
}

/// Names the prefix reader of an optional primitive.
pub(crate) fn scalar_prefix(scalar: Scalar) -> Reference {
    let reader = format!("read_optional_{}", layout::scalar_type(scalar));
    Reference {
        root: Root::Local,
        path: vec![String::from("fixed"), String::from("optional"), reader],
    }
}

/// Writes the existing optional tag and scalar readers once per scalar type.
pub(crate) fn write_scalar_prefix(
    package: &mut Package,
    scalar: Scalar,
) -> Result<(), RenderError> {
    let reference = scalar_prefix(scalar);
    let (name, path) = reference.path.split_last().ok_or(RenderError::Malformed)?;
    let module = package.module(path)?;
    module.doc = String::from("Prefix readers of optional fixed-width values.");
    if !module.locals.insert(name.clone()) {
        return Ok(());
    }
    let writer = &mut module.items;
    let ty = layout::scalar_type(scalar);
    writer.doc("", "///", "Reads the option from the front of the encoding.")?;
    writer.line(format_args!(
        "pub(crate) fn {name}(input: &[u8]) -> Result<(Option<{ty}>, &[u8]), "
    ))?;
    writer.name(decode::error(Root::Local))?;
    writer.text("> {\n")?;
    let mut reader = Source::EMPTY;
    decode::write_scalar(&mut reader, Root::Local, scalar)?;
    write_read(writer, Some(&reader), "    ")?;
    writer.text("}\n\n")
}

/// Writes the prefix reader used by an enclosing event.
pub(crate) fn write_prefix(
    package: &mut Package,
    layouts: &Layouts,
    index: usize,
) -> Result<(), RenderError> {
    let layout = layouts.get(index)?;
    let module = package.module(&layout.path.module)?;
    if !module.locals.insert(String::from("read_optional")) {
        return Ok(());
    }
    let writer = &mut module.items;
    let name = &layout.path.name;
    writer.doc("", "///", "Decodes the SCALE option at the start of the input.")?;
    writer.line(format_args!(
        "pub(crate) fn read_optional(input: &[u8]) -> Result<(Option<{name}>, &[u8]), "
    ))?;
    writer.name(decode::error(Root::Local))?;
    writer.text("> {\n")?;
    let mut reader = Source::EMPTY;
    reader.line(format_args!("{name}::decode"))?;
    write_read(writer, Some(&reader), "    ")?;
    writer.text("}\n\n")
}

/// Writes the existing tag and payload readers in wire order.
fn write_read(
    writer: &mut Source,
    reader: Option<&Source>,
    indent: &str,
) -> Result<(), RenderError> {
    writer.line(format_args!("{indent}let (tag, rest) = "))?;
    writer.name(Reference::new(Root::Local, &["fixed", "scalar"]))?;
    writer.line(format_args!(
        "::<u8>(input)?;\n{indent}match tag {{\n{indent}    0 => Ok((None, rest)),\n"
    ))?;
    if let Some(reader) = reader {
        writer.line(format_args!("{indent}    1 => {{\n{indent}        let (value, rest) = "))?;
        writer.append(reader)?;
        writer.line(format_args!(
            "(rest)?;\n{indent}        Ok((Some(value), rest))\n{indent}    }}\n"
        ))?;
    } else {
        writer.line(format_args!("{indent}    1 => Ok((Some(()), rest)),\n"))?;
    }
    writer.line(format_args!("{indent}    _ => Err("))?;
    writer.name(decode::error(Root::Local))?;
    writer.line(format_args!("::InvalidTag),\n{indent}}}\n"))
}

/// Returns the C mirror of one optional unsigned integer.
fn scalar_mirror(scalar: Scalar) -> Reference {
    let ty = layout::scalar_type(scalar);
    Reference {
        root: Root::Local,
        path: vec![
            String::from("decode"),
            format!("option_{ty}"),
            format!("Optional{}", ty.to_ascii_uppercase()),
        ],
    }
}

/// Writes the C option carrier for an unsigned integer.
fn write_scalar_mirror(package: &mut Package, scalar: Scalar) -> Result<(), RenderError> {
    let mirror = scalar_mirror(scalar);
    let (name, path) = mirror.path.split_last().ok_or(RenderError::Malformed)?;
    let parent = package.module(&[String::from("decode")])?;
    if parent.doc.is_empty() {
        parent.doc = String::from("The C decoding and publication of SCALE values.");
    }
    let module = package.module(path)?;
    if !module.locals.insert(name.clone()) {
        return Ok(());
    }
    module.doc = String::from("The C layout of an optional unsigned integer.");
    let writer = &mut module.items;
    let ty = layout::scalar_type(scalar);
    writer.doc("", "///", &format!("The C representation of an optional `{ty}`."))?;
    writer.line(format_args!("#[repr(C)]\npub struct {name} {{\n    /// The SCALE variant index.\n    pub kind: u8,\n    /// The initialized bytes before the payload.\n    pub padding: [u8; size_of::<{ty}>() - 1],\n    /// The integer payload.\n    pub value: {ty},\n}}\n\n"))?;
    writer.line(format_args!("const _: () = assert!(size_of::<{name}>() == 2 * size_of::<{ty}>() && align_of::<{name}>() == align_of::<{ty}>() && core::mem::offset_of!({name}, value) == size_of::<{ty}>(), \"the tag and aligned integer\");\n\nimpl From<Option<{ty}>> for {name} {{\n    fn from(value: Option<{ty}>) -> Self {{\n        let (kind, value) = match value {{\n            Some(value) => (1, value),\n            None => (0, 0),\n        }};\n        Self {{ kind, padding: [0; size_of::<{ty}>() - 1], value }}\n    }}\n}}\n\n"))
}

/// Writes the carrier and conversion once per payload layout.
pub(crate) fn write_mirror(
    package: &mut Package,
    layouts: &Layouts,
    element: &Element,
) -> Result<(), RenderError> {
    let index = match *element {
        Element::Scalar(scalar) => return write_scalar_mirror(package, scalar),
        Element::Layout(index) => index,
    };
    let layout = layouts.get(index)?;
    let padded = padding::needed(layouts, index)?;
    padding::write(package, layouts, index)?;
    let padding = layout.align.checked_sub(1).ok_or(RenderError::Malformed)?;
    let name = format!("Optional{}", layout.path.name);
    package::registry_docs(package, &layout.path.module, &layout.source)?;
    let module = package.module(&layout.path.module)?;
    if !module.locals.insert(name.clone()) {
        return Ok(());
    }
    let writer = &mut module.items;
    let payload = export::interface(structure::reference(layouts, index)?);
    writer.doc("", "///", &format!("The C representation of an optional {}.", layout.source))?;
    writer.text("#[derive(Clone, Copy)]\n")?;
    writer.line(format_args!("#[repr(C)]\npub struct {name} {{\n"))?;
    writer.doc("    ", "///", "The SCALE variant index.")?;
    writer.text("    pub kind: u8,\n")?;
    if padding != 0 {
        writer.doc("    ", "///", "The initialized bytes before the aligned payload.")?;
        writer.line(format_args!("    pub padding: [u8; {padding}],\n"))?;
    }
    writer.doc("    ", "///", "The payload bytes, all zero for tag zero.")?;
    writer.text("    pub value: ")?;
    padding::write_name(writer, &layout.path.module, layouts, index)?;
    writer.text(",\n}\n\n")?;
    let align = layout.align;
    let size = layout.size.checked_add(align).ok_or(RenderError::SizeOverflow)?;
    writer.line(format_args!(
        "const _: () = assert!(size_of::<{name}>() == {size} && align_of::<{name}>() == {align}, \"the tag and its aligned payload\");\n\nimpl From<Option<"
    ))?;
    writer.name(payload.clone())?;
    writer.line(format_args!(">> for {name} {{\n    fn from(value: Option<"))?;
    writer.name(payload.clone())?;
    writer.text(">) -> Self {\n        let (kind, value) = match value {\n            Some(value) => (1, value),\n            None => (0, ")?;
    decode::write_empty(
        writer,
        layouts,
        &layout.path.module,
        element,
        Depth::ROOT,
        Root::Interface,
    )?;
    writer.text("),\n        };\n")?;
    writer.text("        Self { kind, ")?;
    if padding != 0 {
        writer.line(format_args!("padding: [0; {padding}], "))?;
    }
    if padded {
        writer.text("value: ")?;
        padding::write_name(writer, &layout.path.module, layouts, index)?;
        writer.text("::from(value)")?;
    } else {
        writer.text("value")?;
    }
    writer.text(" }\n    }\n}\n\n")
}
