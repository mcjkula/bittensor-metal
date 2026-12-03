//! The C carriers of compact sequence items, decoded through the SCALE compact primitive.

use metadata::depth::Depth;

use crate::header::Target;
use crate::header::layout::{FieldType, Scalar, Struct, View};
use crate::names::{self, DefinitionKind, TypeName};
use crate::rust::import::{Reference, Root};
use crate::rust::layout::{self, Element, Layouts};
use crate::rust::naming::{self, ItemPath};
use crate::rust::source::{Package, Source};
use crate::rust::{self, RenderError, decode, sequence, structure};

/// The module of the C carriers of compact sequence items.
const COMPACT: &str = "compact";

/// One compact item, with its representation in C.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Compact {
    /// Where the value is declared.
    path: ItemPath,
    /// The C declaration it mirrors.
    c_name: String,
    /// The field that holds its decoded value.
    element: Element,
    /// The unsigned scalar encoded as a compact.
    scalar: Scalar,
}

impl Compact {
    /// Returns what holds the result of decoding the compact.
    pub const fn element(&self) -> &Element {
        &self.element
    }

    /// Returns the name of the carrier, as the package of `root` names it.
    pub fn reference(&self, root: Root) -> Reference {
        let mut path = self.path.module.clone();
        path.push(self.path.name.clone());
        Reference { root, path }
    }
}

/// Returns the carrier of `cursor` when its compact encodes an unsigned scalar.
pub fn lower(
    target: &Target<'_>,
    layouts: &Layouts,
    cursor: &View,
) -> Result<Option<Compact>, RenderError> {
    let cname = cursor.item_value_type.as_deref().ok_or(RenderError::Malformed)?;
    lower_named(target, layouts, cname)
}

/// Returns the named C carrier of a compact unsigned integer.
pub(crate) fn lower_named(
    target: &Target<'_>,
    layouts: &Layouts,
    cname: &str,
) -> Result<Option<Compact>, RenderError> {
    let view = target.view_types.iter().find(|view| view.name == cname);
    let view = view.ok_or(RenderError::Malformed)?;
    lower_view(&target.runtime_name.type_prefix, layouts, view)
}

/// Resolves a matched compact declaration to its scalar and output type.
pub(crate) fn lower_view(
    type_prefix: &str,
    layouts: &Layouts,
    view: &Struct,
) -> Result<Option<Compact>, RenderError> {
    let [field] = view.fields.as_slice() else { return Err(RenderError::Malformed) };
    if field.array_len.is_some() {
        return Ok(None);
    }
    let element = match &field.ty {
        FieldType::Scalar(scalar) => Element::Scalar(*scalar),
        FieldType::Named(name) => {
            Element::Layout(layouts.index(name).ok_or(RenderError::Malformed)?)
        }
        FieldType::Fields(_)
        | FieldType::UnionFields(_)
        | FieldType::Pointer { target: _, many: _ }
        | FieldType::Size
        | FieldType::Slice => return Ok(None),
    };
    let scalar = scalar(layouts, &element, Depth::ROOT)?;
    let Some(scalar) = scalar else { return Ok(None) };
    let position = view.name.strip_prefix(type_prefix).ok_or(RenderError::Malformed)?;
    let request = TypeName { path: &[position.as_bytes()], kind: DefinitionKind::Composite };
    let name = names::rust_types(&[request])
        .map_err(RenderError::RustName)?
        .pop()
        .ok_or(RenderError::Malformed)?;
    let path = ItemPath {
        module: vec![
            String::from(sequence::SEQUENCE),
            String::from(COMPACT),
            naming::module_name(position.as_bytes())?,
        ],
        name,
    };
    Ok(Some(Compact { path, c_name: view.name.clone(), element, scalar }))
}

/// Returns the unsigned scalar inside a compact carrier.
fn scalar(
    layouts: &Layouts,
    element: &Element,
    depth: Depth,
) -> Result<Option<Scalar>, RenderError> {
    match *element {
        Element::Scalar(scalar @ (Scalar::U8 | Scalar::U16 | Scalar::U32 | Scalar::U64)) => {
            Ok(Some(scalar))
        }
        Element::Scalar(_) => Ok(None),
        Element::Layout(index) => {
            let layout = layouts.get(index)?;
            let [field] = layout.fields.as_slice() else { return Ok(None) };
            if field.len.is_some() || layout.encoded_bytes != layout.size {
                return Ok(None);
            }
            scalar(layouts, &field.element, depth.descend().map_err(rust::too_deep)?)
        }
    }
}

/// Declares `compact` and its decoder in the interface package.
pub fn write(
    package: &mut Package,
    layouts: &Layouts,
    compact: &Compact,
) -> Result<(), RenderError> {
    let family = package.module(&[String::from(sequence::SEQUENCE), String::from(COMPACT)])?;
    family.doc = String::from("The C carriers of compact sequence items.");
    let module = package.module(&compact.path.module)?;
    if !module.doc.is_empty() {
        return Ok(());
    }
    let name = &compact.path.name;
    let c_name = &compact.c_name;
    module.doc = format!("The layout of the compact item `{c_name}`.");
    let _: bool = module.locals.insert(name.clone());
    let writer = &mut module.items;
    writer.doc("", "///", &format!("The value of the compact item `{c_name}`."))?;
    writer.line(format_args!(
        "#[derive(Debug, Clone, Copy, PartialEq, Eq)]\n#[repr(C)]\npub struct {name} {{\n"
    ))?;
    writer.doc("    ", "///", "The value held by the compact.")?;
    writer.text("    pub value: ")?;
    match compact.element {
        Element::Scalar(scalar) => writer.text(layout::scalar_type(scalar))?,
        Element::Layout(index) => writer.name(structure::reference(layouts, index)?)?,
    }
    writer.text(",\n}\n\n")?;
    let (size, align) = layouts.element_layout(&compact.element)?;
    writer.line(format_args!(
        "const _: () = assert!(size_of::<{name}>() == {size}, \"`{c_name}` is {size} bytes\");\n"
    ))?;
    writer.line(format_args!("const _: () = assert!(align_of::<{name}>() == {align}, \"`{c_name}` is aligned to {align}\");\n\n"))?;
    write_reader(writer, layouts, compact)
}

/// Writes the method reading one compact from the front of the input.
fn write_reader(
    writer: &mut Source,
    layouts: &Layouts,
    compact: &Compact,
) -> Result<(), RenderError> {
    writer.line(format_args!("impl {} {{\n", compact.path.name))?;
    writer.doc("    ", "///", "Reads this compact and returns the bytes after it.")?;
    writer.text("    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), ")?;
    let error = decode::error(Root::Local);
    writer.name(error.clone())?;
    writer.text("> {\n        let (raw, rest) = ")?;
    writer.name(Reference::new(Root::Scale, &["compact"]))?;
    writer.line(format_args!(
        "::decode::<{}>(input).map_err(",
        layout::scalar_type(compact.scalar)
    ))?;
    writer.name(error)?;
    writer.text("::Compact)?;\n        Ok((Self { value: ")?;
    construct(writer, layouts, &compact.element, Depth::ROOT)?;
    writer.text(" }, rest))\n    }\n}\n")
}

/// Writes the initializer of a transparent compact field.
fn construct(
    writer: &mut Source,
    layouts: &Layouts,
    element: &Element,
    depth: Depth,
) -> Result<(), RenderError> {
    let Element::Layout(index) = *element else { return writer.text("raw") };
    let [field] = layouts.get(index)?.fields.as_slice() else { return Err(RenderError::Malformed) };
    writer.name(structure::reference(layouts, index)?)?;
    writer.line(format_args!(" {{ {}: ", field.name))?;
    construct(writer, layouts, &field.element, depth.descend().map_err(rust::too_deep)?)?;
    writer.text(" }")
}
