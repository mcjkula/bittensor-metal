//! Events whose variants have distinct fixed payloads.

use crate::rust::decode::variant::Variant;
use crate::rust::decode::variant::event::geometry::{self, Extent};
use crate::rust::decode::variant::event::large;
use crate::rust::decode::variant::event::payload::{Field, Payload};
use crate::rust::import::{Reference, Root};
use crate::rust::layout::Layouts;
use crate::rust::source::{Package, Source, Visibility};
use crate::rust::{RenderError, decode, naming};

/// The alternatives of a SCALE variant and its frozen C carrier.
pub(crate) struct Alternatives<'source> {
    /// The native module shared by the type and its prefix reader.
    pub module: &'source [String],
    /// The native type.
    pub name: &'source str,
    /// The frozen C mirror.
    pub mirror: &'source str,
    /// The declared SCALE tags.
    pub variants: &'source [Variant],
    /// The decoded fields for each tag.
    pub payloads: &'source [Option<Payload>],
}

/// Minimum byte gap between the largest and second-largest enum variants that triggers
/// `clippy::large_enum_variant` under the carried `clippy.toml`.
const LARGE_ENUM_VARIANT_BYTES: u32 = 64;

/// Maximum estimated match lines kept inline before splitting payload readers.
const MAX_MATCH_BUDGET_LINES: usize = 64;

/// Maximum alternative payload structs kept in the owning module before splitting.
const MAX_VARIANT_TYPES: usize = 10;

/// Maximum formatted lines in a `From::from` match before splitting arms into helpers.
const MAX_FROM_MATCH_LINES: usize = 70;

/// Maximum formatted column width used when estimating `From::from` arm wrapping.
const MAX_FORMATTED_WIDTH: usize = 100;

/// Smallest two-digit decimal value.
const MIN_TWO_DIGIT: usize = 10;

/// Smallest three-digit decimal value.
const MIN_THREE_DIGIT: usize = 100;

/// Smallest four-digit decimal value.
const MIN_FOUR_DIGIT: usize = 1_000;

impl Alternatives<'_> {
    /// Returns whether any alternative borrows the encoded input.
    pub(crate) fn borrows(&self) -> bool {
        self.payloads.iter().flatten().any(Payload::is_borrowed)
    }

    /// Emits `#[expect(clippy::large_enum_variant)]` whenever the native `no_std` `Copy` enum's
    /// largest-to-second-largest variant size gap reaches Clippy's threshold.
    pub(crate) fn write_inline_record_expectation(
        &self,
        writer: &mut Source,
        layouts: &Layouts,
        reader: &str,
    ) -> Result<(), RenderError> {
        if self.payloads.len() < 2 {
            return Ok(());
        }
        let mut largest: u32 = 0;
        let mut second: u32 = 0;
        for payload in self.payloads {
            let size = match payload {
                Some(payload) => payload.native_layout(layouts)?.0,
                None => 0,
            };
            if size >= largest {
                second = largest;
                largest = size;
            } else if size > second {
                second = size;
            }
        }
        if largest.saturating_sub(second) > LARGE_ENUM_VARIANT_BYTES {
            let path = self.module.join("::");
            writer.line(format_args!(
                r#"#[expect(clippy::large_enum_variant, reason = "crate::{path}::{reader} returns the decoded variant without allocation")]
"#
            ))?;
        }
        Ok(())
    }

    /// Returns the native type's lifetime as written by a reader.
    pub(crate) fn lifetime(&self) -> &str {
        if self.borrows() { "<'_>" } else { "" }
    }
}

/// Writes the native variants and their complete SCALE decoder.
pub(crate) fn write_native(
    writer: &mut Source,
    alternatives: &Alternatives<'_>,
    layouts: &Layouts,
    doc: &str,
) -> Result<(), RenderError> {
    writer.doc("", "///", doc)?;
    alternatives.write_inline_record_expectation(writer, layouts, "read")?;
    let ty = alternatives.name;
    let borrowed = alternatives.borrows();
    if borrowed {
        writer.line(format_args!("#[derive(Debug, Clone, Copy)]\npub enum {ty}<'input> {{\n"))?;
    } else {
        let equality = supports_equality(alternatives.payloads);
        writer.line(format_args!("#[derive(Debug, Clone, Copy{equality})]\npub enum {ty} {{\n"))?;
    }
    // reason: one payload decision was made for each metadata variant.
    let mut entries: Vec<_> = alternatives.variants.iter().zip(alternatives.payloads).collect();
    if ty.ends_with("Error") {
        entries.sort_unstable_by(|(left, _), (right, _)| left.name.cmp(&right.name));
    }
    for (variant, payload) in entries {
        let name = &variant.name;
        writer.doc("    ", "///", &format!("The upstream `{}` variant.", variant.source))?;
        if let Some(payload) = payload {
            writer.line(format_args!("    {name} {{\n"))?;
            write_fields(writer, &payload.fields, layouts, FieldDeclaration::Variant, "        ")?;
            writer.text("    },\n")?;
        } else {
            writer.line(format_args!("    {name},\n"))?;
        }
    }
    writer.text("}\n\n")?;
    Ok(())
}

/// Lists the equality derives when all native fields have equality.
fn supports_equality(payloads: &[Option<Payload>]) -> &str {
    if payloads.iter().flatten().all(Payload::supports_equality) { ", PartialEq, Eq" } else { "" }
}

/// Writes the complete-input event decoder.
pub(crate) fn write_complete(
    writer: &mut Source,
    alternatives: &Alternatives<'_>,
) -> Result<(), RenderError> {
    let lifetime = alternatives.lifetime();
    writer.doc("", "///", "Decodes the complete SCALE event.")?;
    writer.line(format_args!("pub fn decode(encoded: &[u8]) -> Result<Event{lifetime}, "))?;
    writer.name(decode::error(Root::Local))?;
    writer.text("> {\n    ")?;
    writer.name(Reference::new(Root::Local, &["fixed", "complete"]))?;
    writer.text("(encoded, read)\n}\n\n")
}

/// Reports whether the payload branches need separate functions to fit the line budget.
fn split_payloads(payloads: &[Option<Payload>]) -> bool {
    let mut lines: usize = 0;
    for payload in payloads {
        let branch = match payload {
            Some(payload) => payload.fields.len().saturating_mul(2).saturating_add(4),
            None => 1,
        };
        lines = lines.saturating_add(branch);
    }
    lines > MAX_MATCH_BUDGET_LINES
}

/// Writes the prefix reader, selecting the fields by their metadata tag.
pub(crate) fn read_variants(
    writer: &mut Source,
    alternatives: &Alternatives<'_>,
    layouts: &Layouts,
    visibility: &str,
) -> Result<(), RenderError> {
    let split = split_payloads(alternatives.payloads);
    let lifetime = alternatives.lifetime();
    let ty = alternatives.name;
    writer.doc("", "///", "Reads the tagged value at the front of the encoding.")?;
    writer.line(format_args!(
        "{visibility}fn read(input: &[u8]) -> Result<({ty}{lifetime}, &[u8]), "
    ))?;
    writer.name(decode::error(Root::Local))?;
    writer.text("> {\n    let (tag, rest) = ")?;
    decode::write_scalar(writer, Root::Local, crate::header::layout::Scalar::U8)?;
    writer.text("(input)?;\n    match tag {\n")?;
    // reason: one payload decision was made for each metadata variant.
    for (variant, payload) in alternatives.variants.iter().zip(alternatives.payloads) {
        let name = &variant.name;
        let index = variant.index;
        match payload {
            Some(_) if split => {
                writer.line(format_args!("        {index} => read_{index}(rest),\n"))?
            }
            Some(payload) => {
                writer.line(format_args!("        {index} => {{\n"))?;
                read_payload(writer, layouts, ty, variant, payload, "            ")?;
                writer.text("        }\n")?;
            }
            None => writer.line(format_args!("        {index} => Ok(({ty}::{name}, rest)),\n"))?,
        }
    }
    writer.text("        _ => Err(")?;
    writer.name(decode::error(Root::Local))?;
    writer.text("::InvalidTag),\n    }\n}\n")?;
    if !split {
        return Ok(());
    }
    // reason: one payload decision was made for each metadata variant.
    for (variant, payload) in alternatives.variants.iter().zip(alternatives.payloads) {
        let Some(payload) = payload else { continue };
        let index = variant.index;
        writer.line(format_args!("\n/// Reads the fields of `{}`.\nfn read_{index}(rest: &[u8]) -> Result<({ty}{lifetime}, &[u8]), ", variant.source))?;
        writer.name(decode::error(Root::Local))?;
        writer.text("> {\n")?;
        read_payload(writer, layouts, ty, variant, payload, "    ")?;
        writer.text("}\n")?;
    }
    Ok(())
}

/// Writes one sequence of field readers and binds their results to its typed alternative.
fn read_payload(
    writer: &mut Source,
    layouts: &Layouts,
    ty: &str,
    variant: &Variant,
    payload: &Payload,
    indent: &str,
) -> Result<(), RenderError> {
    for field in &payload.fields {
        field.write_read(writer, layouts, indent)?;
    }
    let name = &variant.name;
    let fields = field_initializers(payload);
    writer.line(format_args!("{indent}Ok(({ty}::{name} {{ {fields} }}, rest))\n"))
}

/// The declaration where an event field appears.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FieldDeclaration {
    Variant,
    NativeRecord,
    ForeignRecord,
}

/// Writes fields of one payload with native or C visibility.
pub(crate) fn write_fields(
    writer: &mut Source,
    fields: &[Field],
    layouts: &Layouts,
    declaration: FieldDeclaration,
    indent: &str,
) -> Result<(), RenderError> {
    let public = if declaration == FieldDeclaration::Variant { "" } else { "pub " };
    let root =
        if declaration == FieldDeclaration::ForeignRecord { Root::Interface } else { Root::Local };
    for field in fields {
        let name = field.name();
        let padding = field.padding();
        if root == Root::Interface && !padding.is_zero() {
            writer.doc(indent, "///", &format!("The initialized bytes before `{name}`."))?;
            writer.line(format_args!("{indent}pub padding_{name}: [u8; {padding}],\n"))?;
        }
        writer.doc(indent, "///", &format!("The `{name}` field of this event."))?;
        if name.len() == 1 {
            write_field_expectation(writer, indent)?;
        }
        writer.line(format_args!("{indent}{public}{name}: "))?;
        field.write_type(writer, layouts, root)?;
        writer.text(",\n")?;
    }
    Ok(())
}

/// Preserves an upstream single-letter field name in a declaration or binding.
pub(crate) fn write_field_expectation(
    writer: &mut Source,
    indent: &str,
) -> Result<(), RenderError> {
    writer.line(format_args!(
        "{indent}#[expect(clippy::min_ident_chars, reason = \"the scale-info field name\")]\n"
    ))
}

/// Returns the field bindings in SCALE order.
pub(crate) fn field_names(payload: &Payload) -> String {
    let names: Vec<&str> = payload.fields.iter().map(Field::name).collect();
    names.join(", ")
}

/// Returns the field initializers for payload readers in SCALE order.
pub(crate) fn field_initializers(payload: &Payload) -> String {
    let fields: Vec<String> =
        payload.fields.iter().map(|field| decode::payload_initializer(field.name())).collect();
    fields.join(", ")
}

/// Writes the fixed C carrier with initialized storage for every alternative.
pub(crate) fn write_carrier(
    package: &mut Package,
    alternatives: &Alternatives<'_>,
    layouts: &Layouts,
) -> Result<(), RenderError> {
    let (size, align) = geometry::union_extent(alternatives.payloads)?;
    let carriers = write_payloads(package, alternatives, layouts, size, align)?;
    let module = package.module(alternatives.module)?;
    let _: bool = module.locals.insert(String::from(alternatives.mirror));
    let _: bool = module.locals.insert(String::from("Payload"));
    write_union(&mut module.items, alternatives, size, align, &carriers)?;
    let visibility = if carriers.is_empty() { Visibility::Public } else { Visibility::Private };
    if large::partitioned(alternatives) {
        write_record_declaration(&mut module.items, alternatives.mirror, size, align, visibility)?;
        write_partitioned_conversion(&mut module.items, alternatives, &carriers, size, align)
    } else {
        write_conversion(&mut module.items, alternatives, layouts, size, align, visibility)
    }
}

/// Places named alternatives in child modules when the record and union leave too few type slots.
fn write_payloads(
    package: &mut Package,
    alternatives: &Alternatives<'_>,
    layouts: &Layouts,
    size: Extent,
    align: Extent,
) -> Result<Vec<Reference>, RenderError> {
    let split = alternatives.payloads.iter().flatten().count() > MAX_VARIANT_TYPES;
    let mut carriers = Vec::new();
    // reason: one payload decision was made for each metadata variant.
    for (variant, payload) in alternatives.variants.iter().zip(alternatives.payloads) {
        let Some(payload) = payload else { continue };
        let name = payload_struct_name(variant);
        let mut path = Vec::from(alternatives.module);
        let module = if split {
            // reason: each child contains at most MAX_VARIANT_TYPES alternative records.
            let group = carriers.len() / MAX_VARIANT_TYPES;
            path.push(format!("alternatives_{group}"));
            let child = package.private_module(&path)?;
            child.doc = format!("The C alternatives of `{}`.", alternatives.name);
            child
        } else {
            package.module(&path)?
        };
        if !module.locals.insert(name.clone()) {
            return Err(RenderError::ImportCollision);
        }
        let visibility = if split { Visibility::Private } else { Visibility::Public };
        write_payload(
            &mut module.items,
            &name,
            &variant.source,
            payload,
            layouts,
            size,
            visibility,
        )?;
        if split {
            if large::partitioned(alternatives) {
                write_publication(
                    &mut module.items,
                    alternatives,
                    variant,
                    payload,
                    layouts,
                    size,
                    align,
                )?;
            }
            path.push(name);
            crate::growth::push(
                &mut carriers,
                Reference { root: Root::Local, path },
                crate::rust::MAX_ITEMS,
            )
            .map_err(RenderError::Growth)?;
        }
    }
    Ok(carriers)
}

/// Writes one C alternative, filling unused union storage with explicit bytes.
pub(crate) fn write_payload(
    writer: &mut Source,
    name: &str,
    source: &str,
    payload: &Payload,
    layouts: &Layouts,
    size: Extent,
    visibility: Visibility,
) -> Result<(), RenderError> {
    let visibility = match visibility {
        Visibility::Private => "pub(crate)",
        Visibility::Public => "pub",
    };
    writer.doc("", "///", &format!("The fixed C fields of the `{source}` variant."))?;
    writer.line(format_args!(
        "#[derive(Clone, Copy)]\n#[repr(C)]\n{visibility} struct {name} {{\n"
    ))?;
    write_fields(writer, &payload.fields, layouts, FieldDeclaration::ForeignRecord, "    ")?;
    let unused = size.subtract(payload.size)?;
    if !unused.is_zero() {
        writer.doc("    ", "///", "The initialized bytes after the selected payload.")?;
        writer.line(format_args!("    pub padding: [u8; {unused}],\n"))?;
    }
    let align = payload.align;
    writer.line(format_args!("}}\n\nconst _: () = assert!(size_of::<{name}>() == {size} && align_of::<{name}>() == {align}, \"the initialized payload\");\n\n"))
}

/// Writes the C union with a complete byte member for fieldless tags.
fn write_union(
    writer: &mut Source,
    alternatives: &Alternatives<'_>,
    size: Extent,
    align: Extent,
    carriers: &[Reference],
) -> Result<(), RenderError> {
    let visibility = if carriers.is_empty() { "pub " } else { "" };
    let mut carriers = carriers.iter();
    writer.line(format_args!("/// The storage shared by the C alternatives.\n#[derive(Clone, Copy)]\n#[repr(C)]\n{visibility}union Payload {{\n"))?;
    // reason: one payload decision was made for each metadata variant.
    for (variant, payload) in alternatives.variants.iter().zip(alternatives.payloads) {
        if payload.is_some() {
            let member = union_member_name(variant)?;
            writer.doc("    ", "///", &format!("The `{}` payload.", variant.source))?;
            writer.line(format_args!("    {visibility}{member}: "))?;
            if let Some(carrier) = carriers.next() {
                writer.name(carrier.clone())?;
            } else {
                writer.text(&payload_struct_name(variant))?;
            }
            writer.text(",\n")?;
        }
    }
    writer.doc("    ", "///", "The initialized storage for the fieldless variants.")?;
    writer.line(format_args!("    {visibility}inactive: [u8; {size}],\n}}\n\nconst _: () = assert!(size_of::<Payload>() == {size} && align_of::<Payload>() == {align}, \"the shared storage of the alternatives\");\n\n"))
}

/// Writes the C tag, union, and native conversion.
fn write_conversion(
    writer: &mut Source,
    alternatives: &Alternatives<'_>,
    layouts: &Layouts,
    size: Extent,
    align: Extent,
    visibility: Visibility,
) -> Result<(), RenderError> {
    write_record_declaration(writer, alternatives.mirror, size, align, visibility)?;
    let padding = align.subtract(Extent::ONE)?;
    write_match(writer, alternatives, layouts, size, padding)
}

/// Writes the tag, explicit gap and C union.
fn write_record_declaration(
    writer: &mut Source,
    mirror: &str,
    size: Extent,
    align: Extent,
    visibility: Visibility,
) -> Result<(), RenderError> {
    let visibility = match visibility {
        Visibility::Private => "",
        Visibility::Public => "pub ",
    };
    let padding = align.subtract(Extent::ONE)?;
    let total = size.add(align)?;
    writer.line(format_args!("/// The C representation of the tagged value.\n#[derive(Clone, Copy)]\n#[repr(C)]\npub struct {mirror} {{\n    /// The SCALE variant index.\n    {visibility}kind: u8,\n"))?;
    if !padding.is_zero() {
        writer.text("    /// The initialized bytes before the payload.\n")?;
        writer.line(format_args!("    {visibility}padding: [u8; {padding}],\n"))?;
    }
    writer.line(format_args!("    /// The selected variant payload.\n    {visibility}value: Payload,\n}}\n\nconst _: () = assert!(size_of::<{mirror}>() == {total} && align_of::<{mirror}>() == {align} && core::mem::offset_of!({mirror}, value) == {align}, \"the tag and aligned payload\");\n\n"))?;
    Ok(())
}

/// Writes an exhaustive match whose branches call the private publication functions.
fn write_partitioned_conversion(
    writer: &mut Source,
    alternatives: &Alternatives<'_>,
    carriers: &[Reference],
    size: Extent,
    align: Extent,
) -> Result<(), RenderError> {
    let mut location = Vec::from(alternatives.module);
    location.push(String::from(alternatives.name));
    let native = Reference { root: Root::Interface, path: location };
    let lifetime = alternatives.lifetime();
    let mirror = alternatives.mirror;
    let path = alternatives.module.join("::");
    let enum_name = alternatives.name;
    writer.text("impl From<")?;
    writer.name(native.clone())?;
    writer.line(format_args!("{lifetime}> for {mirror} {{\n    #[expect(clippy::too_many_lines, reason = \"one arm for each runtime_interface::{path}::{enum_name} variant\")]\n    fn from(event: "))?;
    writer.name(native.clone())?;
    writer.line(format_args!("{lifetime}) -> Self {{\n        match event {{\n"))?;
    let padding = align.subtract(Extent::ONE)?;
    let mut carriers = carriers.iter();
    // reason: there is one payload decision for each variant in metadata order.
    for (variant, payload) in alternatives.variants.iter().zip(alternatives.payloads) {
        let index = variant.index;
        let name = &variant.name;
        writer.text("            ")?;
        writer.name(native.clone())?;
        if let Some(payload) = payload {
            let carrier = carriers.next().ok_or(RenderError::Malformed)?;
            let mut call = carrier.clone();
            let member = call.path.last_mut().ok_or(RenderError::Malformed)?;
            *member = format!("publish_{index}");
            writer.line(format_args!("::{name}(fields) => "))?;
            writer.name(call)?;
            let borrow = if payload.passed_by_reference()? { "&" } else { "" };
            writer.line(format_args!("({borrow}fields),\n"))?;
        } else {
            writer.line(format_args!("::{name} => Self {{ kind: {index}, "))?;
            if !padding.is_zero() {
                writer.line(format_args!("padding: [0; {padding}], "))?;
            }
            writer.line(format_args!("value: Payload {{ inactive: [0; {size}] }} }},\n"))?;
        }
    }
    writer.text("        }\n    }\n}\n")
}

/// Converts one native payload in the private module of its C alternative.
fn write_publication(
    writer: &mut Source,
    alternatives: &Alternatives<'_>,
    variant: &Variant,
    payload: &Payload,
    layouts: &Layouts,
    size: Extent,
    align: Extent,
) -> Result<(), RenderError> {
    let native = large::native_payload(alternatives, variant, Root::Interface);
    let lifetime = if payload.is_borrowed() { "<'_>" } else { "" };
    let mut path = Vec::from(alternatives.module);
    path.push(String::from(alternatives.mirror));
    let record = Reference { root: Root::Local, path };
    let mut union = record.clone();
    let member = union.path.last_mut().ok_or(RenderError::Malformed)?;
    *member = String::from("Payload");
    let name = &variant.source;
    let index = variant.index;
    writer.doc("", "///", &format!("Publishes the C event of the upstream `{name}` variant."))?;
    let (borrow, dereference) = if payload.passed_by_reference()? { ("&", "*") } else { ("", "") };
    writer.line(format_args!("pub(crate) fn publish_{index}(fields: {borrow}"))?;
    writer.name(native.clone())?;
    writer.line(format_args!("{lifetime}) -> "))?;
    writer.name(record.clone())?;
    writer.text(" {\n    let ")?;
    writer.name(native)?;
    writer.line(format_args!(" {{ {} }} = {dereference}fields;\n    ", field_names(payload)))?;
    writer.name(record)?;
    writer.line(format_args!(" {{ kind: {index}, "))?;
    let padding = align.subtract(Extent::ONE)?;
    if !padding.is_zero() {
        writer.line(format_args!("padding: [0; {padding}], "))?;
    }
    writer.text("value: ")?;
    writer.name(union)?;
    write_union_member(writer, variant, payload, size, layouts)?;
    writer.text(" }\n}\n\n")
}

/// Writes the match that associates each native alternative with its C tag and active payload.
fn write_match(
    writer: &mut Source,
    alternatives: &Alternatives<'_>,
    layouts: &Layouts,
    size: Extent,
    padding: Extent,
) -> Result<(), RenderError> {
    let mirror = alternatives.mirror;
    let mut location = Vec::from(alternatives.module);
    location.push(String::from(alternatives.name));
    let native = Reference { root: Root::Interface, path: location };
    let lifetime = alternatives.lifetime();
    writer.text("impl From<")?;
    writer.name(native.clone())?;
    writer.line(format_args!("{lifetime}> for {mirror} {{\n"))?;
    if match_exceeds_lines(alternatives, size, layouts)? {
        let path = alternatives.module.join("::");
        let enum_name = alternatives.name;
        writer.line(format_args!(
            "    #[expect(clippy::too_many_lines, reason = \"one arm for each runtime_interface::{path}::{enum_name} variant\")]\n"
        ))?;
    }
    writer.text("    fn from(event: ")?;
    writer.name(native.clone())?;
    writer.line(format_args!(
        "{lifetime}) -> Self {{\n        let (kind, value) = match event {{\n"
    ))?;
    // reason: one payload decision was made for each metadata variant.
    for (variant, payload) in alternatives.variants.iter().zip(alternatives.payloads) {
        writer.text("            ")?;
        writer.name(native.clone())?;
        let name = &variant.name;
        let index = variant.index;
        if let Some(payload) = payload {
            let fields = field_names(payload);
            writer.line(format_args!("::{name} {{ {fields} }} => ({index}, "))?;
            write_initialized(writer, variant, payload, size, layouts)?;
            writer.text("),\n")?;
        } else {
            writer.line(format_args!(
                "::{name} => ({index}, Payload {{ inactive: [0; {size}] }}),\n"
            ))?;
        }
    }
    writer.text("        };\n")?;
    if padding.is_zero() {
        writer.text("        Self { kind, value }\n")?;
    } else {
        writer.line(format_args!("        Self {{ kind, padding: [0; {padding}], value }}\n"))?;
    }
    writer.text("    }\n}\n\n")
}

/// Writes the conversion of a standalone composite into its C representation.
pub(crate) fn write_record_conversion(
    writer: &mut Source,
    mirror: &str,
    native: Reference,
    lifetime: &str,
    payload: &Payload,
    layouts: &Layouts,
) -> Result<(), RenderError> {
    writer.text("impl From<")?;
    writer.name(native.clone())?;
    writer.line(format_args!("{lifetime}> for {mirror} {{\n    fn from(decoded: "))?;
    writer.name(native.clone())?;
    writer.line(format_args!("{lifetime}) -> Self {{\n"))?;
    if payload.fields.iter().any(|field| field.name().len() == 1) {
        write_field_expectation(writer, "        ")?;
    }
    writer.text("        let ")?;
    writer.name(native)?;
    let fields = field_names(payload);
    writer.line(format_args!(" {{ {fields} }} = decoded;\n        Self {{ "))?;
    write_initialized_fields(writer, payload, layouts)?;
    let size = payload.size.round(payload.align)?;
    let padding = size.subtract(payload.size)?;
    if !padding.is_zero() {
        writer.line(format_args!("padding: [0; {padding}], "))?;
    }
    writer.text("}\n    }\n}\n")
}

/// Writes the active alternative with all of the C union's unused bytes initialized.
fn write_initialized(
    writer: &mut Source,
    variant: &Variant,
    payload: &Payload,
    size: Extent,
    layouts: &Layouts,
) -> Result<(), RenderError> {
    writer.text("Payload")?;
    write_union_member(writer, variant, payload, size, layouts)
}

/// Writes the selected union member with initialized inactive bytes.
fn write_union_member(
    writer: &mut Source,
    variant: &Variant,
    payload: &Payload,
    size: Extent,
    layouts: &Layouts,
) -> Result<(), RenderError> {
    let member = union_member_name(variant)?;
    let name = payload_struct_name(variant);
    writer.line(format_args!(" {{ {member}: {name} {{ "))?;
    write_initialized_fields(writer, payload, layouts)?;
    let unused = size.subtract(payload.size)?;
    if !unused.is_zero() {
        writer.line(format_args!("padding: [0; {unused}], "))?;
    }
    writer.text(" } }")
}

/// Names the C payload struct of one variant, avoiding the bare `Error` type name (ERR-4).
fn payload_struct_name(variant: &Variant) -> String {
    if variant.name == "Error" { String::from("ErrorPayload") } else { variant.name.clone() }
}

/// Names the C union member of one variant, expanding abbreviated `err` to `error` (NAME-4).
fn union_member_name(variant: &Variant) -> Result<String, RenderError> {
    let member = naming::field_name(variant.source.as_bytes())?;
    if member == "err" { Ok(String::from("error")) } else { Ok(member) }
}

/// Estimates whether the formatted `From::from` match exceeds Clippy's 70-line function limit.
fn match_exceeds_lines(
    alternatives: &Alternatives<'_>,
    size: Extent,
    layouts: &Layouts,
) -> Result<bool, RenderError> {
    let mut lines: usize = 3;
    let enum_len = alternatives.name.len();
    // reason: one payload decision was made for each metadata variant.
    for (variant, payload) in alternatives.variants.iter().zip(alternatives.payloads) {
        let arm = variant_arm_lines(enum_len, variant, payload.as_ref(), size, layouts)?;
        lines = lines.saturating_add(arm);
    }
    Ok(lines > MAX_FROM_MATCH_LINES)
}

/// Estimates the formatted line count of one `From::from` match arm.
fn variant_arm_lines(
    enum_len: usize,
    variant: &Variant,
    payload: Option<&Payload>,
    size: Extent,
    layouts: &Layouts,
) -> Result<usize, RenderError> {
    let index_len = decimal_len(usize::from(variant.index));
    let Some(payload) = payload else {
        let header_len =
            12_usize.saturating_add(enum_len).saturating_add(2).saturating_add(variant.name.len());
        let tail_len = decimal_len(usize::try_from(size.bytes64).unwrap_or(0));
        let single =
            header_len.saturating_add(30).saturating_add(index_len).saturating_add(tail_len);
        return Ok(if single <= MAX_FORMATTED_WIDTH { 1 } else { 3 });
    };
    let fields = field_names(payload);
    let member = union_member_name(variant)?;
    let struct_name = payload_struct_name(variant);
    let mut init_len: usize = 0;
    let mut init_count: usize = 0;
    for field in &payload.fields {
        if !field.padding().is_zero() {
            init_count = init_count.saturating_add(1);
            init_len = init_len.saturating_add(field.name().len().saturating_add(18));
        }
        init_count = init_count.saturating_add(1);
        let mut probe = Source::EMPTY;
        field.write_conversion(&mut probe, layouts)?;
        init_len = init_len.saturating_add(probe.estimated_len());
    }
    if !size.subtract(payload.size)?.is_zero() {
        init_count = init_count.saturating_add(1);
        init_len = init_len.saturating_add(16);
    }
    let pat_head =
        12_usize.saturating_add(enum_len).saturating_add(2).saturating_add(variant.name.len());
    let pat_len = pat_head.saturating_add(3).saturating_add(fields.len()).saturating_add(2);
    let pat_lines = if pat_len.saturating_add(5) <= MAX_FORMATTED_WIDTH {
        1
    } else {
        payload.fields.len().saturating_add(2)
    };
    let prefix = member.len().saturating_add(2).saturating_add(struct_name.len()).saturating_add(3);
    let single = pat_len
        .saturating_add(17)
        .saturating_add(index_len)
        .saturating_add(prefix)
        .saturating_add(init_len)
        .saturating_add(5);
    let braced = 29_usize
        .saturating_add(index_len)
        .saturating_add(prefix)
        .saturating_add(init_len)
        .saturating_add(4);
    let member_line = 20_usize.saturating_add(prefix).saturating_add(init_len).saturating_add(3);
    Ok(if pat_lines == 1 && single <= MAX_FORMATTED_WIDTH {
        1
    } else if pat_lines == 1 && braced <= MAX_FORMATTED_WIDTH {
        3
    } else if member_line <= MAX_FORMATTED_WIDTH {
        pat_lines.saturating_add(5)
    } else {
        pat_lines.saturating_add(init_count).saturating_add(6)
    })
}

/// Returns the decimal digit count of `value`.
const fn decimal_len(value: usize) -> usize {
    if value < MIN_TWO_DIGIT {
        1
    } else if value < MIN_THREE_DIGIT {
        2
    } else if value < MIN_FOUR_DIGIT {
        3
    } else {
        4
    }
}

/// Initializes the decoded fields and the gaps preceding them.
fn write_initialized_fields(
    writer: &mut Source,
    payload: &Payload,
    layouts: &Layouts,
) -> Result<(), RenderError> {
    for field in &payload.fields {
        let field_name = field.name();
        let padding = field.padding();
        if !padding.is_zero() {
            writer.line(format_args!("padding_{field_name}: [0; {padding}], "))?;
        }
        field.write_conversion(writer, layouts)?;
    }
    Ok(())
}
