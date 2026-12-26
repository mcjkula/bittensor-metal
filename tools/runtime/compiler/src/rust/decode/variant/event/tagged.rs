//! Named SCALE variants nested inside the fields of an event.

use metadata::depth::Depth;
use metadata::registry::{TypeDef, TypeId};

use crate::growth;
use crate::header::layout::{FieldType, Struct};
use crate::rust::decode::variant::Variant;
use crate::rust::decode::variant::event::distinct::{self, Alternatives};
use crate::rust::decode::variant::event::geometry::{self, Extent};
use crate::rust::decode::variant::event::payload::{Lower, Payload};
use crate::rust::decode::variant::event::{self, large};
use crate::rust::import::{Reference, Root};
use crate::rust::layout::Layouts;
use crate::rust::naming::{self, ItemPath};
use crate::rust::source::{Package, Visibility};
use crate::rust::{self, RenderError, package};

/// The decoded alternatives and C layout of one nested variant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tagged {
    path: ItemPath,
    source: String,
    mirror: String,
    variants: Vec<Variant>,
    payloads: Vec<Option<Payload>>,
}

impl Tagged {
    /// Admits the matching metadata variant and C union.
    pub(crate) fn lower(
        lower: &Lower<'_, '_>,
        name: &str,
        id: TypeId,
        depth: Depth,
    ) -> Result<Option<Self>, RenderError> {
        let Some(carrier) = lower.view(name) else { return Ok(None) };
        if carrier.type_id != Some(lower.model.canonical_id(id)) {
            return Ok(None);
        }
        let ty = lower.model.require(id).map_err(RenderError::Model)?;
        let mut path = if let Some(path) = lower.names.for_id(lower.model, id) {
            path.clone()
        } else {
            let Some(path) = structural_path(&ty.path, lower.type_prefix, name)? else {
                return Ok(None);
            };
            path
        };
        if ty.recursive || event::alternatives(carrier).is_none() {
            return Ok(None);
        }
        let depth = depth.descend().map_err(rust::too_deep)?;
        let Some(VariantPayloads { payloads, variants }) = variants(lower, id, carrier, depth)?
        else {
            return Ok(None);
        };
        if lower.inputs.iter().any(|input| input.path == path) {
            path.module.push(String::from("view"));
            path.name.push_str("View");
        }
        let mirror = format!("{}Record", path.name);
        Ok(Some(Self { path, source: source(lower, id)?, mirror, variants, payloads }))
    }

    /// Reports whether all native variants implement equality.
    pub(crate) fn supports_equality(&self) -> bool {
        self.payloads.iter().flatten().all(Payload::supports_equality)
    }

    /// Adds the layouts needed to decode the active fields of this type.
    pub(crate) fn layouts(&self, output: &mut Vec<usize>) -> Result<(), RenderError> {
        for payload in self.payloads.iter().flatten() {
            payload.layouts(output)?;
        }
        Ok(())
    }

    /// Returns the width and alignment of this C carrier.
    pub(crate) fn layout(&self) -> Result<(Extent, Extent), RenderError> {
        let (size, align) = geometry::union_extent(&self.payloads)?;
        Ok((size.add(align)?, align))
    }

    /// Returns the native 64-bit Rust `(size, align)` of this enum.
    pub(crate) fn native_layout(&self, layouts: &Layouts) -> Result<(u32, u32), RenderError> {
        let mut max_size: u32 = 0;
        let mut max_align: u32 = 1;
        let mut data_variants: usize = 0;
        let mut has_niche = false;
        for payload in self.payloads.iter().flatten() {
            let (size, align) = payload.native_layout(layouts)?;
            max_size = max_size.max(size);
            max_align = max_align.max(align);
            data_variants = data_variants.saturating_add(1);
            has_niche |= payload.has_niche();
        }
        let niche_elides_tag = data_variants == 1 && has_niche && self.payloads.len() == 2;
        let total = if self.payloads.len() <= 1 || niche_elides_tag {
            max_size
        } else {
            max_size.checked_add(max_align).ok_or(RenderError::SizeOverflow)?
        };
        let padded = total.checked_next_multiple_of(max_align).ok_or(RenderError::SizeOverflow)?;
        Ok((padded, max_align))
    }

    /// Reports whether an alternative borrows the input.
    pub(crate) fn is_borrowed(&self) -> bool {
        self.payloads.iter().flatten().any(Payload::is_borrowed)
    }

    /// Reports whether an alternative uses the named C cursor.
    pub(crate) fn borrows(&self, name: &str) -> bool {
        self.payloads.iter().flatten().any(|payload| payload.borrows(name))
    }

    /// Names the type as it is declared in the selected package.
    pub(crate) fn reference(&self, root: Root) -> Reference {
        let mut path = self.path.module.clone();
        path.push(self.path.name.clone());
        Reference { root, path }
    }

    /// Names the C mirror from an event export.
    pub(crate) fn mirror(&self) -> Reference {
        let mut path = self.path.module.clone();
        path.push(self.mirror.clone());
        Reference { root: Root::Local, path }
    }

    /// Names the native prefix reader.
    pub(crate) fn reader(&self) -> Reference {
        let mut path = self.path.module.clone();
        path.push(String::from("read"));
        Reference { root: Root::Local, path }
    }

    /// Writes the native declaration and prefix reader once.
    pub(crate) fn write_interface(
        &self,
        package: &mut Package,
        layouts: &Layouts,
        visibility: Visibility,
    ) -> Result<(), RenderError> {
        if package.module(&self.path.module)?.locals.contains(&self.path.name) {
            return Ok(());
        }
        for payload in self.payloads.iter().flatten() {
            payload.write_interface(package, layouts)?;
        }
        package::registry_docs(package, &self.path.module, &format!("`{}`", self.source))?;
        let module = package.module(&self.path.module)?;
        if !module.locals.insert(self.path.name.clone()) {
            return Ok(());
        }
        let _: bool = module.locals.insert(String::from("read"));
        let doc = format!("The SCALE variants of `{}`.", self.source);
        let alternatives = self.alternatives();
        let reader = match visibility {
            Visibility::Public => "pub ",
            Visibility::Private => "pub(crate) ",
        };
        if large::partitioned(&alternatives) {
            let ranges = large::write_types(package, &alternatives, layouts, &doc)?;
            let writer = &mut package.module(alternatives.module)?.items;
            large::write_selector(writer, &alternatives, &ranges, reader)
        } else {
            distinct::write_native(&mut module.items, &alternatives, layouts, &doc)?;
            distinct::read_variants(&mut module.items, &alternatives, layouts, reader)
        }
    }

    /// Writes the matching C carrier once.
    pub(crate) fn write_mirror(
        &self,
        package: &mut Package,
        layouts: &Layouts,
    ) -> Result<(), RenderError> {
        for payload in self.payloads.iter().flatten() {
            payload.write_mirrors(package, layouts)?;
        }
        package::registry_docs(package, &self.path.module, &format!("`{}`", self.source))?;
        if package.module(&self.path.module)?.locals.contains(&self.mirror) {
            return Ok(());
        }
        distinct::write_carrier(package, &self.alternatives(), layouts)
    }

    /// Names the type and its alternatives for the common variant emitters.
    fn alternatives(&self) -> Alternatives<'_> {
        Alternatives {
            module: &self.path.module,
            name: &self.path.name,
            mirror: &self.mirror,
            variants: &self.variants,
            payloads: &self.payloads,
        }
    }
}

/// Gives an anonymous instance of `Result` or `Option` its C field's position.
fn structural_path(
    path: &[&[u8]],
    prefix: &str,
    c_name: &str,
) -> Result<Option<ItemPath>, RenderError> {
    let name = match path {
        [b"Result"] => "ResultKind",
        [b"Option"] => "OptionKind",
        _ => return Ok(None),
    };
    let stem = c_name.strip_prefix(prefix).ok_or(RenderError::Malformed)?;
    let position = stem.strip_suffix("Value").unwrap_or(stem);
    let position = position.strip_suffix("View").unwrap_or(position);
    let module = vec![
        String::from(naming::REGISTRY),
        String::from("variants"),
        naming::module_name(position.as_bytes())?,
    ];
    Ok(Some(ItemPath { module, name: String::from(name) }))
}

/// The wrapped SCALE tags and the corresponding C payloads in the same order.
pub(crate) struct VariantPayloads {
    pub payloads: Vec<Option<Payload>>,
    pub variants: Vec<Variant>,
}

/// Returns the scale-info path used by the native variant name grammar.
pub(crate) fn source(lower: &Lower<'_, '_>, id: TypeId) -> Result<String, RenderError> {
    let ty = lower.model.require(id).map_err(RenderError::Model)?;
    Ok(ty.path.iter().map(|part| naming::text(part)).collect::<Vec<_>>().join("."))
}

/// Matches each metadata tag with its fields in the corresponding C alternative.
pub(crate) fn variants(
    lower: &Lower<'_, '_>,
    id: TypeId,
    carrier: &Struct,
    depth: Depth,
) -> Result<Option<VariantPayloads>, RenderError> {
    let ty = lower.model.require(id).map_err(RenderError::Model)?;
    let TypeDef::Variant(variants) = ty.source.type_def else { return Ok(None) };
    let Some(alternatives) = event::alternatives(carrier) else { return Ok(None) };
    let owner = source(lower, id)?;
    let mut payloads = Vec::new();
    let mut result = Vec::new();
    let mut payload_alternatives = alternatives.iter();
    for variant in variants.iter() {
        let variant = variant.map_err(|_fault| RenderError::Malformed)?;
        let payload = if empty_payload(lower, &variant)? {
            None
        } else {
            let Some(alternative) = payload_alternatives.next() else { return Ok(None) };
            let FieldType::Fields(fields) = &alternative.ty else { return Ok(None) };
            if alternative.array_len.is_some()
                || alternative.source.as_deref() != Some(naming::text(variant.name).as_str())
            {
                return Ok(None);
            }
            let Some(payload) = lower.fields(fields, &variant.fields, depth)? else {
                return Ok(None);
            };
            Some(payload)
        };
        let name = naming::variant_name(lower.model, &owner, &ty.path, &variant, &variants)?;
        let item = Variant { name, source: naming::text(variant.name), index: variant.index };
        growth::push(&mut result, item, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
        growth::push(&mut payloads, payload, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
    }
    if payload_alternatives.next().is_some() {
        return Ok(None);
    }
    Ok(Some(VariantPayloads { payloads, variants: result }))
}

/// Reports whether the tag carries no SCALE bytes and has no C alternative.
fn empty_payload(
    lower: &Lower<'_, '_>,
    variant: &metadata::registry::variant::Variant<'_>,
) -> Result<bool, RenderError> {
    for field in &variant.fields {
        let field = field.map_err(|_failure| RenderError::Malformed)?;
        if lower.model.type_carries_data(field.ty).map_err(RenderError::Model)? {
            return Ok(false);
        }
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use crate::rust::RenderError;
    use crate::rust::decode::variant::Variant;
    use crate::rust::decode::variant::event::payload::tests::oversized_test_payload;
    use crate::rust::decode::variant::event::tagged::Tagged;
    use crate::rust::layout::Layouts;
    use crate::rust::naming::ItemPath;

    #[test]
    fn native_layout_returns_size_overflow_instead_of_panicking() {
        let tagged = Tagged {
            path: ItemPath { module: vec![String::from("m")], name: String::from("Overflow") },
            source: String::from("m.Overflow"),
            mirror: String::from("OverflowRecord"),
            variants: vec![
                Variant { name: String::from("Empty"), source: String::from("Empty"), index: 0 },
                Variant { name: String::from("Huge"), source: String::from("Huge"), index: 1 },
            ],
            payloads: vec![None, Some(oversized_test_payload(u32::MAX - 11))],
        };
        assert_eq!(tagged.native_layout(&Layouts::EMPTY), Err(RenderError::SizeOverflow));
    }
}
