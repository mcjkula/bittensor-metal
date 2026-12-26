//! Module and match partitioning for variants with many declared tags.

use crate::header::layout::Scalar;
use crate::rust::decode::variant::Variant;
use crate::rust::decode::variant::event::distinct::{self, Alternatives, FieldDeclaration};
use crate::rust::decode::variant::event::payload::Payload;
use crate::rust::import::{Reference, Root};
use crate::rust::layout::Layouts;
use crate::rust::source::{Package, Source};
use crate::rust::{RenderError, decode};

/// The largest tag list whose reader can remain one match with local payload readers.
const MAX_INLINE_VARIANTS: usize = 60;

/// The number of tag positions served by one private reader.
const TAGS_PER_READER: u8 = 16;

/// The number of tag positions from which a public module names payload types.
const TAGS_PER_TYPE_MODULE: u8 = 8;

/// Reports whether the enum's payload declarations and readers need their own files.
pub(crate) const fn partitioned(alternatives: &Alternatives<'_>) -> bool {
    alternatives.variants.len() > MAX_INLINE_VARIANTS
}

/// Names the public native payload record of one variant.
pub(crate) fn native_payload(
    alternatives: &Alternatives<'_>,
    variant: &Variant,
    root: Root,
) -> Reference {
    let mut path = Vec::from(alternatives.module);
    // reason: each module owns at most TAGS_PER_TYPE_MODULE distinct tags.
    let group = variant.index / TAGS_PER_TYPE_MODULE;
    path.push(format!("payloads_{group}"));
    path.push(variant.name.clone());
    Reference { root, path }
}

/// Names the event enum from a child reader or C publication module.
fn event_type(alternatives: &Alternatives<'_>, root: Root) -> Reference {
    let mut path = Vec::from(alternatives.module);
    path.push(String::from(alternatives.name));
    Reference { root, path }
}

/// Writes the native definitions and returns the occupied tag ranges.
pub(crate) fn write_types(
    package: &mut Package,
    alternatives: &Alternatives<'_>,
    layouts: &Layouts,
    doc: &str,
) -> Result<Vec<u8>, RenderError> {
    // reason: there is one admission decision for each declared tag.
    for (variant, payload) in alternatives.variants.iter().zip(alternatives.payloads) {
        if let Some(payload) = payload {
            write_type(package, alternatives, variant, payload, layouts)?;
        }
    }
    let ranges = write_readers(package, alternatives, layouts)?;
    let writer = &mut package.module(alternatives.module)?.items;
    write_enum(writer, alternatives, layouts, doc)?;
    Ok(ranges)
}

/// Puts the named payload in the public module of its tag range.
fn write_type(
    package: &mut Package,
    alternatives: &Alternatives<'_>,
    variant: &Variant,
    payload: &Payload,
    layouts: &Layouts,
) -> Result<(), RenderError> {
    let reference = native_payload(alternatives, variant, Root::Local);
    let (name, path) = reference.path.split_last().ok_or(RenderError::Malformed)?;
    let module = package.module(path)?;
    module.doc = String::from("The decoded native payloads in this range of SCALE tags.");
    let _: bool = module.locals.insert(name.clone());
    let writer = &mut module.items;
    let lifetime = if payload.is_borrowed() { "<'input>" } else { "" };
    writer.doc("", "///", &format!("The fields of the upstream `{}` variant.", variant.source))?;
    writer.line(format_args!(
        "#[derive(Debug, Clone, Copy)]
pub struct {name}{lifetime} {{
"
    ))?;
    distinct::write_fields(
        writer,
        &payload.fields,
        layouts,
        FieldDeclaration::NativeRecord,
        "    ",
    )?;
    writer.text(
        "}

",
    )
}

/// Writes one top-level enum member per declared tag.
fn write_enum(
    writer: &mut Source,
    alternatives: &Alternatives<'_>,
    layouts: &Layouts,
    doc: &str,
) -> Result<(), RenderError> {
    writer.doc("", "///", doc)?;
    alternatives.write_inline_record_expectation(writer, layouts, "read")?;
    let ty = alternatives.name;
    let lifetime = if alternatives.borrows() { "<'input>" } else { "" };
    writer.line(format_args!(
        "#[derive(Debug, Clone, Copy)]
pub enum {ty}{lifetime} {{
"
    ))?;
    // reason: there is one admission decision for each declared tag.
    let mut entries: Vec<_> = alternatives.variants.iter().zip(alternatives.payloads).collect();
    if ty.ends_with("Error") {
        entries.sort_unstable_by(|(left, _), (right, _)| left.name.cmp(&right.name));
    }
    for (variant, payload) in entries {
        let name = &variant.name;
        writer.doc("    ", "///", &format!("The upstream `{}` variant.", variant.source))?;
        writer.line(format_args!("    {name}"))?;
        if let Some(payload) = payload {
            writer.text("(")?;
            writer.name(native_payload(alternatives, variant, Root::Local))?;
            if payload.is_borrowed() {
                writer.text("<'input>")?;
            }
            writer.text(")")?;
        }
        writer.text(
            ",
",
        )?;
    }
    writer.text(
        "}

",
    )
}

/// Writes each occupied tag range into a private module.
fn write_readers(
    package: &mut Package,
    alternatives: &Alternatives<'_>,
    layouts: &Layouts,
) -> Result<Vec<u8>, RenderError> {
    let mut ranges = Vec::new();
    for first in (u8::MIN..=u8::MAX).step_by(usize::from(TAGS_PER_READER)) {
        let last = last_tag(first);
        if !alternatives.variants.iter().any(|variant| (first..=last).contains(&variant.index)) {
            continue;
        }
        let mut path = Vec::from(alternatives.module);
        path.push(format!("tags_{first}"));
        let module = package.private_module(&path)?;
        module.doc = format!("The readers for tags {first} through {last}.");
        let _: bool = module.locals.insert(String::from("read"));
        let writer = &mut module.items;
        write_range(writer, alternatives, first, layouts)?;
        ranges.push(first);
    }
    Ok(ranges)
}

/// Writes the typed match and its payload readers for one range.
fn write_range(
    writer: &mut Source,
    alternatives: &Alternatives<'_>,
    first: u8,
    layouts: &Layouts,
) -> Result<(), RenderError> {
    let last = last_tag(first);
    let native = event_type(alternatives, Root::Local);
    writer.line(format_args!(
        "/// Reads the payload of a tag from {first} through {last}.
pub(crate) fn read(tag: u8, rest: &[u8]) -> Result<("
    ))?;
    writer.name(native.clone())?;
    writer.line(format_args!("{}, &[u8]), ", alternatives.lifetime()))?;
    writer.name(decode::error(Root::Local))?;
    writer.text(
        "> {
    match tag {
",
    )?;
    // reason: there is one admission decision for each declared tag.
    for (variant, payload) in alternatives.variants.iter().zip(alternatives.payloads) {
        let index = variant.index;
        if !(first..=last).contains(&index) {
            continue;
        }
        if payload.is_some() {
            writer.line(format_args!(
                "        {index} => read_{index}(rest),
"
            ))?;
        } else {
            writer.line(format_args!("        {index} => Ok(("))?;
            writer.name(native.clone())?;
            writer.line(format_args!(
                "::{}, rest)),
",
                variant.name
            ))?;
        }
    }
    write_invalid_tag(writer)?;
    // reason: there is one admission decision for each declared tag.
    for (variant, payload) in alternatives.variants.iter().zip(alternatives.payloads) {
        if (first..=last).contains(&variant.index)
            && let Some(payload) = payload
        {
            write_payload_reader(writer, alternatives, variant, payload, layouts)?;
        }
    }
    Ok(())
}

/// Reads a known variant payload from the suffix after its tag.
fn write_payload_reader(
    writer: &mut Source,
    alternatives: &Alternatives<'_>,
    variant: &Variant,
    payload: &Payload,
    layouts: &Layouts,
) -> Result<(), RenderError> {
    writer.line(format_args!(
        "
/// Reads the fields of `{}`.
fn read_{}(rest: &[u8]) -> Result<(",
        variant.source, variant.index
    ))?;
    let native = event_type(alternatives, Root::Local);
    writer.name(native.clone())?;
    writer.line(format_args!("{}, &[u8]), ", alternatives.lifetime()))?;
    writer.name(decode::error(Root::Local))?;
    writer.text(
        "> {
",
    )?;
    for field in &payload.fields {
        field.write_read(writer, layouts, "    ")?;
    }
    writer.text("    Ok((")?;
    writer.name(native)?;
    writer.line(format_args!("::{}(", variant.name))?;
    writer.name(native_payload(alternatives, variant, Root::Local))?;
    writer.line(format_args!(
        " {{ {} }}), rest))
}}
",
        distinct::field_initializers(payload)
    ))
}

/// Routes a tag directly to the statically derived reader for its range.
pub(crate) fn write_selector(
    writer: &mut Source,
    alternatives: &Alternatives<'_>,
    ranges: &[u8],
    visibility: &str,
) -> Result<(), RenderError> {
    writer.doc("", "///", "Reads one variant from the front of the input.")?;
    writer.line(format_args!(
        "{visibility}fn read(input: &[u8]) -> Result<({}{}, &[u8]), ",
        alternatives.name,
        alternatives.lifetime()
    ))?;
    writer.name(decode::error(Root::Local))?;
    writer.text(
        "> {
    let (tag, rest) = ",
    )?;
    decode::write_scalar(writer, Root::Local, Scalar::U8)?;
    writer.text(
        "(input)?;
    match tag {
",
    )?;
    for &first in ranges {
        let last = last_tag(first);
        writer.line(format_args!(
            "        {first}..={last} => tags_{first}::read(tag, rest),
"
        ))?;
    }
    write_invalid_tag(writer)
}

/// Returns the final encoded tag in this range.
const fn last_tag(first: u8) -> u8 {
    first.saturating_add(TAGS_PER_READER - 1)
}

/// Closes a read match, rejecting tags absent from the metadata.
fn write_invalid_tag(writer: &mut Source) -> Result<(), RenderError> {
    writer.text("        _ => Err(")?;
    writer.name(decode::error(Root::Local))?;
    writer.text(
        "::InvalidTag),
    }
}
",
    )
}
