//! Inline heterogeneous tuples of fixed, padding-free C layouts.

use metadata::registry::TypeIds;

use crate::header::layout::{Field, FieldType};
use crate::rust::decode::variant::event::geometry::Extent;
use crate::rust::decode::variant::event::payload::Lower;
use crate::rust::import::Root;
use crate::rust::naming::{self, ItemPath};
use crate::rust::source::{Package, Source};
use crate::rust::{self, RenderError, decode, export, package, structure};
use crate::{cast, growth};

/// The fixed layouts of an inline tuple in SCALE order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Tuple {
    path: ItemPath,
    elements: Vec<usize>,
    size: u32,
    align: u32,
}

impl Tuple {
    /// Matches all positional named fields against the metadata's fixed tuple members.
    pub(crate) fn lower(
        lower: &Lower<'_, '_>,
        field: &Field,
        items: &TypeIds<'_>,
    ) -> Result<Option<Self>, RenderError> {
        let FieldType::Fields(fields) = &field.ty else { return Ok(None) };
        let Ok(count) = u32::try_from(fields.len()) else { return Ok(None) };
        if field.array_len.is_some() || count < 2 || items.len() != count {
            return Ok(None);
        }
        let mut elements = Vec::new();
        let mut size: u32 = 0;
        let mut align: u32 = 1;
        let mut stem = String::new();
        // reason: the metadata tuple and its C declaration have the same count, checked above.
        for (position, (member, item)) in fields.iter().zip(items.iter()).enumerate() {
            let expected_name = format!("field_{position}");
            let Some(index) = field_index(lower, &expected_name, member)? else { return Ok(None) };
            let id = item.map_err(|_fault| RenderError::Malformed)?;
            let ty = lower.model.require(id).map_err(RenderError::Model)?;
            let type_index = lower.model.type_index(id).ok_or(RenderError::Malformed)?;
            let layout = lower.layouts.get(index)?;
            if lower.names.get(cast::widen_u32_to_usize(type_index)) != Some(&layout.path)
                || ty.fixed_size != Some(layout.size)
            {
                return Ok(None);
            }
            if !size.is_multiple_of(layout.align) {
                return Ok(None);
            }
            size = size.checked_add(layout.size).ok_or(RenderError::SizeOverflow)?;
            align = align.max(layout.align);
            if position != 0 {
                stem.push('_');
            }
            append_stem(&mut stem, lower.layouts, layout);
            growth::push(&mut elements, index, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
        }
        if !size.is_multiple_of(align) {
            return Ok(None);
        }
        let path = ItemPath {
            module: vec![
                String::from(naming::REGISTRY),
                String::from("tuples"),
                naming::module_name(stem.as_bytes())?,
            ],
            name: String::from("Tuple"),
        };
        Ok(Some(Self { path, elements, size, align }))
    }

    /// Emits the carrier and its prefix decoder once per member tuple.
    pub(crate) fn write_interface(
        &self,
        package: &mut Package,
        layouts: &rust::layout::Layouts,
    ) -> Result<(), RenderError> {
        let mut rendered = Source::EMPTY;
        self.write_body(&mut rendered, layouts)?;
        package::registry_docs(package, &self.path.module, "a fixed SCALE tuple")?;
        let module = package.module(&self.path.module)?;
        if !module.locals.insert(self.path.name.clone()) {
            if module.items != rendered {
                return Err(RenderError::ModuleCollision { module: self.path.module.join("::") });
            }
            return Ok(());
        }
        module.items.append(&rendered)
    }

    /// Adds all fixed fields to the set of required decoders.
    pub(crate) fn layouts(&self, indices: &mut Vec<usize>) -> Result<(), RenderError> {
        for &index in &self.elements {
            growth::push(indices, index, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
        }
        Ok(())
    }

    /// Returns the pinned C width and alignment.
    pub(crate) const fn layout(&self) -> (Extent, Extent) {
        (Extent::same(self.size), Extent::same(self.align))
    }

    /// Returns the number of bytes copied by value.
    pub(crate) const fn byte_len(&self) -> u32 {
        self.size
    }

    /// Names the same padding-free record in the native and C packages.
    pub(crate) fn write_type(&self, writer: &mut Source, root: Root) -> Result<(), RenderError> {
        let mut path = self.path.module.clone();
        path.push(self.path.name.clone());
        let reference = rust::import::Reference { root: Root::Local, path };
        writer.name(if root == Root::Interface { export::interface(reference) } else { reference })
    }

    /// Writes the tuple struct and its prefix reader into `writer`.
    fn write_body(
        &self,
        writer: &mut Source,
        layouts: &rust::layout::Layouts,
    ) -> Result<(), RenderError> {
        writer.text("/// Consecutive fixed SCALE values.\n#[derive(Debug, Clone, Copy, PartialEq, Eq)]\n#[repr(C)]\npub struct Tuple {\n")?;
        for (position, &index) in self.elements.iter().enumerate() {
            let reference = structure::reference(layouts, index)?;
            writer.line(format_args!(
                "    /// The tuple field at index {position}.\n    pub field_{position}: "
            ))?;
            writer.name(reference)?;
            writer.text(",\n")?;
        }
        let size = self.size;
        let align = self.align;
        writer.line(format_args!("}}\n\nconst _: () = assert!(size_of::<Tuple>() == {size} && align_of::<Tuple>() == {align}, \"consecutive C tuple fields\");\n\nimpl Tuple {{\n"))?;
        writer.doc("    ", "///", "Reads the tuple at the start of the input.")?;
        writer.text("    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), ")?;
        writer.name(decode::error(Root::Local))?;
        writer.text("> {\n        let rest = input;\n")?;
        for (position, &index) in self.elements.iter().enumerate() {
            let reference = structure::reference(layouts, index)?;
            writer.line(format_args!("        let (field_{position}, rest) = "))?;
            writer.name(reference)?;
            writer.text("::decode(rest)?;\n")?;
        }
        writer.text("        Ok((Self { ")?;
        for position in 0..self.elements.len() {
            if position != 0 {
                writer.text(", ")?;
            }
            writer.line(format_args!("field_{position}"))?;
        }
        writer.text(" }, rest))\n    }\n}\n")
    }
}

/// Appends the module-qualified stem of one tuple element when another layout shares its leaf name.
fn append_stem(stem: &mut String, layouts: &rust::layout::Layouts, layout: &rust::layout::Layout) {
    let duplicate_leaf = layouts.items().iter().any(|other| {
        other.path.name == layout.path.name && other.path.module != layout.path.module
    });
    if duplicate_leaf {
        for segment in &layout.path.module {
            if segment != naming::REGISTRY {
                stem.push_str(segment);
                stem.push('_');
            }
        }
    }
    stem.push_str(&layout.path.name);
}

/// Returns the fixed layout of a positional C field if it is padding-free.
fn field_index(
    lower: &Lower<'_, '_>,
    name: &str,
    field: &Field,
) -> Result<Option<usize>, RenderError> {
    let FieldType::Named(ty) = &field.ty else { return Ok(None) };
    if field.name != name || field.array_len.is_some() {
        return Ok(None);
    }
    let Some(index) = lower.layouts.index(ty) else { return Ok(None) };
    let layout = lower.layouts.get(index)?;
    Ok(if layout.size == layout.encoded_bytes { Some(index) } else { None })
}
