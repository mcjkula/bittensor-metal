//! A named composite decoded as part of an event.

use metadata::depth::Depth;
use metadata::registry::{TypeDef, TypeId};

use crate::cast;
use crate::rust::decode::variant::event::geometry::Extent;
use crate::rust::decode::variant::event::payload::{Lower, Payload};
use crate::rust::decode::variant::event::{distinct, tagged};
use crate::rust::import::{Reference, Root};
use crate::rust::layout::Layouts;
use crate::rust::naming::{self, ItemPath};
use crate::rust::source::{Package, Visibility};
use crate::rust::{self, RenderError, decode, package};

mod graph;

/// Places an anonymous tuple at its position in the generated declaration.
fn tuple_position(prefix: &str, c_name: &str) -> Result<ItemPath, RenderError> {
    let position = c_name.strip_prefix(prefix).ok_or(RenderError::Malformed)?;
    let stem = position.strip_suffix("View").unwrap_or(position);
    Ok(ItemPath {
        module: vec![
            String::from(naming::REGISTRY),
            String::from("tuples"),
            naming::module_name(stem.as_bytes())?,
        ],
        name: String::from(stem),
    })
}

/// A composite with a matching frozen C declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    item: ItemPath,
    source: String,
    mirror: String,
    payload: Payload,
}

impl Record {
    /// Admits the matching named SCALE composite and C fields.
    pub(crate) fn lower(
        lower: &Lower<'_, '_>,
        name: &str,
        id: TypeId,
        depth: Depth,
    ) -> Result<Option<Self>, RenderError> {
        Self::lower_at(lower, name, id, depth, None)
    }

    /// Admits a composite whose shared scale-info path is ambiguous at this operation.
    pub(crate) fn lower_at(
        lower: &Lower<'_, '_>,
        name: &str,
        id: TypeId,
        depth: Depth,
        position: Option<&ItemPath>,
    ) -> Result<Option<Self>, RenderError> {
        let ty = lower.model.require(id).map_err(RenderError::Model)?;
        let Some(carrier) = lower.views.iter().find(|view| view.name == name) else {
            return Ok(None);
        };
        if ty.recursive || carrier.type_id != Some(id) {
            return Ok(None);
        }
        let index = lower.model.type_index(id).ok_or(RenderError::Malformed)?;
        let positional;
        let candidate = match lower.names.get(cast::widen_u32_to_usize(index)) {
            Some(item) => Some(item),
            None => position,
        };
        let item = if let Some(item) = candidate {
            item
        } else if ty.path.is_empty() && matches!(ty.source.type_def, TypeDef::Tuple(_)) {
            positional = tuple_position(lower.type_prefix, name)?;
            &positional
        } else {
            let stem = name.strip_prefix(lower.type_prefix).ok_or(RenderError::Malformed)?;
            let stem = stem.trim_end_matches("Value").trim_end_matches("View");
            positional = ItemPath {
                module: vec![
                    String::from(naming::REGISTRY),
                    String::from("records"),
                    naming::module_name(stem.as_bytes())?,
                ],
                name: String::from("Output"),
            };
            &positional
        };
        let depth = depth.descend().map_err(rust::too_deep)?;
        let payload = match ty.source.type_def {
            TypeDef::Composite(fields) => lower.fields(&carrier.fields, &fields, depth)?,
            TypeDef::Tuple(items) => lower.tuple(&carrier.fields, &items, depth)?,
            TypeDef::Variant(_)
            | TypeDef::Sequence(_)
            | TypeDef::Array { len: _, ty: _ }
            | TypeDef::Primitive(_)
            | TypeDef::Compact(_)
            | TypeDef::BitSequence(_) => None,
        };
        let Some(payload) = payload else { return Ok(None) };
        let source =
            if ty.path.is_empty() { carrier.source.clone() } else { tagged::source(lower, id)? };
        let mut item = item.clone();
        if lower.inputs.iter().any(|input| input.path == item) {
            item.module.push(String::from("view"));
            item.name.push_str("View");
        }
        let mirror = format!("{}Record", item.name);
        let mut record = Self { item, source, mirror, payload };
        graph::partition(&mut record, lower.layouts)?;
        Ok(Some(record))
    }

    /// Adds the layouts needed to decode the fields.
    pub(crate) fn layouts(&self, output: &mut Vec<usize>) -> Result<(), RenderError> {
        self.payload.layouts(output)
    }

    /// Returns the size and alignment of the C composite.
    pub(crate) fn layout(&self) -> Result<(Extent, Extent), RenderError> {
        let alignment = self.payload.align;
        Ok((self.payload.size.round(alignment)?, alignment))
    }

    /// Returns the native 64-bit Rust `(size, align)` of this composite.
    pub(crate) fn native_layout(&self, layouts: &Layouts) -> Result<(u32, u32), RenderError> {
        self.payload.native_layout(layouts)
    }

    /// Reports whether a field borrows the input.
    pub(crate) fn is_borrowed(&self) -> bool {
        self.payload.is_borrowed()
    }

    /// Reports whether a field uses the named C cursor.
    pub(crate) fn borrows(&self, name: &str) -> bool {
        self.payload.borrows(name)
    }

    /// Names the native record through the interface package.
    pub(crate) fn native(&self, root: Root) -> Reference {
        let mut path = self.item.module.clone();
        path.push(self.item.name.clone());
        Reference { root, path }
    }

    /// Names the C version of this record.
    pub(crate) fn mirror(&self) -> Reference {
        let mut path = self.item.module.clone();
        path.push(self.mirror.clone());
        Reference { root: Root::Local, path }
    }

    /// Writes the native composite and prefix reader.
    pub(crate) fn write_interface(
        &self,
        package: &mut Package,
        layouts: &Layouts,
        reader: Visibility,
    ) -> Result<(), RenderError> {
        if package.module(&self.item.module)?.locals.contains(&self.item.name) {
            return Ok(());
        }
        self.payload.write_interface(package, layouts)?;
        package::registry_docs(package, &self.item.module, &format!("`{}`", self.source))?;
        let module = package.module(&self.item.module)?;
        if !module.locals.insert(self.item.name.clone()) {
            return Ok(());
        }
        let _: bool = module.locals.insert(String::from("read"));
        let writer = &mut module.items;
        let name = &self.item.name;
        writer.doc("", "///", &format!("The decoded fields of `{}`.", self.source))?;
        let lifetime = if self.is_borrowed() { "<'input>" } else { "" };
        writer.line(format_args!(
            "#[derive(Debug, Clone, Copy)]\npub struct {name}{lifetime} {{\n"
        ))?;
        distinct::write_fields(
            writer,
            &self.payload.fields,
            layouts,
            distinct::FieldDeclaration::NativeRecord,
            "    ",
        )?;
        writer.line(format_args!("}}\n\nimpl{lifetime} {name}{lifetime} {{\n"))?;
        writer.doc("    ", "///", "Reads the fields of this composite in SCALE order.")?;
        let input = if self.is_borrowed() { "&'input [u8]" } else { "&[u8]" };
        let visibility = match reader {
            Visibility::Public => "pub",
            Visibility::Private => "pub(crate)",
        };
        writer.line(format_args!(
            "    {visibility} fn read(rest: {input}) -> Result<(Self, {input}), "
        ))?;
        writer.name(decode::error(Root::Local))?;
        writer.text("> {\n")?;
        for field in &self.payload.fields {
            field.write_read(writer, layouts, "        ")?;
        }
        let fields = distinct::field_names(&self.payload);
        writer.line(format_args!("        Ok((Self {{ {fields} }}, rest))\n    }}\n}}\n"))
    }

    /// Writes the completely initialized C version of this composite.
    pub(crate) fn write_mirror(
        &self,
        package: &mut Package,
        layouts: &Layouts,
    ) -> Result<(), RenderError> {
        self.payload.write_mirrors(package, layouts)?;
        package::registry_docs(package, &self.item.module, &format!("`{}`", self.source))?;
        let module = package.module(&self.item.module)?;
        if !module.locals.insert(self.mirror.clone()) {
            return Ok(());
        }
        let writer = &mut module.items;
        let (size, _) = self.layout()?;
        distinct::write_payload(
            writer,
            &self.mirror,
            &self.mirror,
            &self.payload,
            layouts,
            size,
            Visibility::Public,
        )?;
        distinct::write_record_conversion(
            writer,
            &self.mirror,
            self.native(Root::Interface),
            if self.is_borrowed() { "<'_>" } else { "" },
            &self.payload,
            layouts,
        )
    }
}
