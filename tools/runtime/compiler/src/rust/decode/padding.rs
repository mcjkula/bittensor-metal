//! C mirrors of fixed outputs with initialized padding.

use metadata::depth::Depth;

use crate::rust::import::{Reference, Root};
use crate::rust::layout::{self, Element, Layout, LayoutField, Layouts};
use crate::rust::source::{Package, Source};
use crate::rust::{self, RenderError, export, package, structure};

/// Returns whether the fixed layout has bytes outside its encoded fields.
pub(crate) fn needed(layouts: &Layouts, index: usize) -> Result<bool, RenderError> {
    let layout = layouts.get(index)?;
    Ok(layout.size != layout.encoded_bytes)
}

/// Writes the C type's name at the current module.
pub(crate) fn write_name(
    writer: &mut Source,
    current: &[String],
    layouts: &Layouts,
    index: usize,
) -> Result<(), RenderError> {
    let layout = layouts.get(index)?;
    if !needed(layouts, index)? {
        return writer.name(export::interface(structure::reference(layouts, index)?));
    }
    let name = record_name(layout);
    if layout.path.module == current {
        return writer.text(&name);
    }
    let mut path = layout.path.module.clone();
    path.push(name);
    writer.name(Reference { root: Root::Local, path })
}

/// Writes a C mirror and its conversion from a fixed native output.
pub(crate) fn write(
    package: &mut Package,
    layouts: &Layouts,
    index: usize,
) -> Result<(), RenderError> {
    write_at_depth(package, layouts, index, Depth::ROOT)
}

/// Writes one reachable C mirror within the layout nesting budget.
fn write_at_depth(
    package: &mut Package,
    layouts: &Layouts,
    index: usize,
    depth: Depth,
) -> Result<(), RenderError> {
    if !needed(layouts, index)? {
        return Ok(());
    }
    let layout = layouts.get(index)?;
    let name = record_name(layout);
    package::registry_docs(package, &layout.path.module, &layout.source)?;
    let module = package.module(&layout.path.module)?;
    if !module.locals.insert(name.clone()) {
        return Ok(());
    }
    for field in &layout.fields {
        if let Element::Layout(child) = field.element {
            let below = depth.descend().map_err(rust::too_deep)?;
            write_at_depth(package, layouts, child, below)?;
        }
    }
    let writer = &mut package.module(&layout.path.module)?.items;
    writer.doc(
        "",
        "///",
        &format!("The fixed C representation of {} with initialized padding.", layout.source),
    )?;
    writer.text("#[derive(Clone, Copy)]\n")?;
    writer.line(format_args!("#[repr(C)]\npub struct {name} {{\n"))?;
    let members = write_members(writer, layouts, layout)?;
    writer.text("}\n\n")?;
    let size = layout.size;
    let align = layout.align;
    writer.line(format_args!("const _: () = assert!(size_of::<{name}>() == {size} && align_of::<{name}>() == {align}, \"every output byte is initialized\");\n\nimpl From<"))?;
    let native = export::interface(structure::reference(layouts, index)?);
    writer.name(native.clone())?;
    writer.line(format_args!("> for {name} {{\n    fn from(value: "))?;
    writer.name(native)?;
    writer.text(") -> Self {\n        Self {\n")?;
    writer.append(&members)?;
    writer.text("        }\n    }\n}\n\n")
}

/// Writes record fields and returns their initializers in C order.
fn write_members(
    writer: &mut Source,
    layouts: &Layouts,
    layout: &Layout,
) -> Result<Source, RenderError> {
    let mut initial = Source::EMPTY;
    let mut offset: u32 = 0;
    for field in &layout.fields {
        let (size, align) = layouts.element_layout(&field.element)?;
        let start = offset.checked_next_multiple_of(align).ok_or(RenderError::SizeOverflow)?;
        if start != offset {
            let bytes = start.checked_sub(offset).ok_or(RenderError::Malformed)?;
            let name = format!("padding_before_{}", field.name);
            write_gap(writer, &mut initial, &name, bytes)?;
        }
        write_field(writer, &mut initial, layouts, layout, field)?;
        let bytes = size.checked_mul(field.len.unwrap_or(1)).ok_or(RenderError::SizeOverflow)?;
        offset = start.checked_add(bytes).ok_or(RenderError::SizeOverflow)?;
    }
    if layout.size != offset {
        let bytes = layout.size.checked_sub(offset).ok_or(RenderError::Malformed)?;
        write_gap(writer, &mut initial, "tail_padding", bytes)?;
    }
    Ok(initial)
}

/// Writes a zeroed gap and its initializer.
fn write_gap(
    writer: &mut Source,
    initial: &mut Source,
    name: &str,
    bytes: u32,
) -> Result<(), RenderError> {
    writer.doc("    ", "///", "The initialized bytes of this C layout gap.")?;
    writer.line(format_args!("    pub {name}: [u8; {bytes}],\n"))?;
    initial.line(format_args!("            {name}: [0; {bytes}],\n"))
}

/// Writes a field and its conversion when the embedded layout also has padding.
fn write_field(
    writer: &mut Source,
    initial: &mut Source,
    layouts: &Layouts,
    layout: &Layout,
    field: &LayoutField,
) -> Result<(), RenderError> {
    let name = &field.name;
    writer.doc("    ", "///", &format!("The C field `{}` of this record.", field.source))?;
    writer.line(format_args!("    pub {name}: "))?;
    if field.len.is_some() {
        writer.text("[")?;
    }
    match field.element {
        Element::Scalar(scalar) => writer.text(layout::scalar_type(scalar))?,
        Element::Layout(child) => write_name(writer, &layout.path.module, layouts, child)?,
    }
    if let Some(count) = field.len {
        writer.line(format_args!("; {count}]"))?;
    }
    writer.text(",\n")?;
    initial.line(format_args!("            {name}: "))?;
    if let Element::Layout(child) = field.element
        && needed(layouts, child)?
    {
        if field.len.is_some() {
            initial.line(format_args!("value.{name}.map("))?;
            write_name(initial, &layout.path.module, layouts, child)?;
            initial.text("::from)")?;
        } else {
            write_name(initial, &layout.path.module, layouts, child)?;
            initial.line(format_args!("::from(value.{name})"))?;
        }
    } else {
        initial.line(format_args!("value.{name}"))?;
    }
    initial.text(",\n")
}

/// Returns the C mirror's name.
fn record_name(layout: &Layout) -> String {
    format!("{}Record", layout.path.name)
}
