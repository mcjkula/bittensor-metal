//! Dispatch to a generated encoder for the selected C union payload.

use metadata::depth::Depth;
use metadata::registry::variant::Variants;

use crate::growth;
use crate::header::layout::{Field, FieldType};
use crate::rust::extrinsic::encode::{self, Encoder};
use crate::rust::source::Source;
use crate::rust::{self, RenderError, export, literal, naming};

/// Maximum arms of a dispatch function under the `PlainStyle` function budget.
const TAGS_PER_MATCH: u8 = 12;

/// Number of complete payload visitors in each emitted module.
const PAYLOADS_PER_FILE: usize = 12;

/// Number of tag interval dispatches in each emitted module.
const SELECTORS_PER_FILE: usize = 6;

/// One distinct walk of a C union payload.
struct Payload {
    /// All tags selecting this payload and its wire layout.
    tags: Vec<u8>,
    /// The payload's walker body.
    body: Source,
}

/// Writes the selected tag and visits only the corresponding payload.
pub(crate) fn write(
    encoder: &mut Encoder<'_, '_>,
    variants: &Variants<'_>,
    fields: &[Field],
    name: &str,
    c_name: &str,
    module: &str,
) -> Result<(), RenderError> {
    let offset = encoder.declarations.offsets(fields)?.get(1).copied().unwrap_or([0, 0]);
    let payloads = payloads(encoder, variants, fields)?;
    let [first, ..] = payloads.as_slice() else { return Err(RenderError::Malformed) };
    let pointer = Encoder::at("input", offset);
    let writer = &mut encoder.output;
    writer.line(format_args!(
        "/// Visits the active fields of `{c_name}`.\n///\n/// # Safety\n///\n\
         /// The caller initializes the variant tag and selected payload and lends all referenced objects.\n\
         pub(crate) unsafe fn {name}(input: *const u8, depth: Depth, encoder: &mut Encoder<'_>) -> Result<(), EncodeError> {{\n\
         // {} the caller initializes the variant tag.\n\
         let tag = unsafe {{ crate::extrinsic::call::read::<u8>(input) }};\n",
        export::SAFETY_TAG,
    ))?;
    if payloads.len() == 1 && first.body == Source::EMPTY {
        dispatch_empty(writer, &first.tags)?;
        return writer.text("}\n\n");
    }
    let selector = format!("{name}_payload");
    writer.line(format_args!(
        "    let payload = {selector}(tag).ok_or(EncodeError::InvalidValue)?;\n\
         encoder.bytes(&[tag])?;\n\
         if let crate::extrinsic::call::Payload::Fields(visit) = payload {{\n\
             // {} the caller initializes the selected variant, including every reference.\n\
             unsafe {{ visit({pointer}, depth, encoder) }}?;\n\
         }}\n    Ok(())\n}}\n\n",
        export::SAFETY_TAG,
    ))?;
    selectors(encoder, &selector, &payloads, c_name, module)?;
    write_payload_files(encoder, &selector, &payloads, c_name, module)
}

/// Writes bounded groups of payload visitors outside the discriminant dispatch file.
fn write_payload_files(
    encoder: &mut Encoder<'_, '_>,
    selector: &str,
    payloads: &[Payload],
    c_name: &str,
    module: &str,
) -> Result<(), RenderError> {
    let dispatch = core::mem::replace(&mut encoder.output, Source::EMPTY);
    let (groups, tail) = payloads.as_chunks::<PAYLOADS_PER_FILE>();
    let groups = groups.iter().map(<[_; PAYLOADS_PER_FILE]>::as_slice);
    for (group, members) in groups.chain(core::iter::once(tail)).enumerate() {
        for (position, payload) in members.iter().enumerate() {
            if payload.body == Source::EMPTY {
                continue;
            }
            let index = group.saturating_mul(PAYLOADS_PER_FILE).saturating_add(position);
            write_payload(&mut encoder.output, selector, index, &payload.body)?;
        }
        if encoder.output != Source::EMPTY {
            let contents = core::mem::replace(&mut encoder.output, Source::EMPTY);
            encoder
                .output
                .text("use crate::extrinsic::call::{Depth, EncodeError, Encoder};\n\n")?;
            encoder.output.append(&contents)?;
            encoder.finish(
                payload_module(module, group),
                format!("Selected payloads of `{c_name}`."),
            )?;
        }
    }
    encoder.output = dispatch;
    Ok(())
}

/// Emits the visitor for one tag's selected body.
fn write_payload(
    writer: &mut Source,
    selector: &str,
    index: usize,
    body: &Source,
) -> Result<(), RenderError> {
    writer.line(format_args!(
        "/// Visits the payload for the selected tag.\n///\n/// # Safety\n///\n\
         /// The caller initializes the selected payload and lends all referenced objects.\n\
         pub(crate) unsafe fn {selector}_{index}(input: *const u8, depth: Depth, encoder: &mut Encoder<'_>) -> Result<(), EncodeError> {{\n\
         let _ = (input, depth, &encoder);\n"
    ))?;
    writer.append(body)?;
    writer.text("    Ok(())\n}\n\n")
}

/// Names the file holding a group of selected payload visitors.
fn payload_module(module: &str, group: usize) -> String {
    format!("{module}_payload{group}")
}

/// Groups tags whose C payloads visit identical metadata fields.
fn payloads(
    encoder: &mut Encoder<'_, '_>,
    variants: &Variants<'_>,
    fields: &[Field],
) -> Result<Vec<Payload>, RenderError> {
    let alternatives = match fields {
        [_] => &[][..],
        [
            _,
            Field { ty: FieldType::UnionFields(alternatives), name: _, array_len: _, source: _ },
        ] => alternatives,
        _ => return Err(RenderError::Malformed),
    };
    let mut payloads: Vec<Payload> = Vec::new();
    for variant in variants {
        let variant = variant.map_err(|_failure| RenderError::Malformed)?;
        let ids = variant
            .fields
            .iter()
            .map(|item| item.map(|item| item.ty))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_failure| RenderError::Malformed)?;
        let expected = naming::text(variant.name);
        let selected =
            alternatives.iter().find(|field| field.source.as_deref() == Some(expected.as_str()));
        let selected = selected.map(encode::record).transpose()?.unwrap_or(&[]);
        let previous = core::mem::replace(&mut encoder.output, Source::EMPTY);
        encoder.members(&ids, selected, "input", Depth::ROOT)?;
        let body = core::mem::replace(&mut encoder.output, previous);
        if let Some(payload) = payloads.iter_mut().find(|payload| payload.body == body) {
            growth::push(&mut payload.tags, variant.index, rust::MAX_ITEMS)
                .map_err(RenderError::Growth)?;
        } else {
            let payload = Payload { tags: vec![variant.index], body };
            growth::push(&mut payloads, payload, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
        }
    }
    Ok(payloads)
}

/// Emits a tag check for an enum with no payload bytes.
fn dispatch_empty(writer: &mut Source, tags: &[u8]) -> Result<(), RenderError> {
    let tags = literal::tag_pattern(tags)?;
    writer.line(format_args!(
        "    let _ = depth;\n    match tag {{\n        {tags} => encoder.bytes(&[tag]),\n        _ => Err(EncodeError::InvalidValue),\n    }}\n"
    ))
}

/// Writes bounded matches that visit the selected payload.
fn selectors(
    encoder: &mut Encoder<'_, '_>,
    name: &str,
    payloads: &[Payload],
    carrier: &str,
    module: &str,
) -> Result<(), RenderError> {
    let writer = &mut encoder.output;
    selector_head(writer, name, "")?;
    if payloads.len() <= usize::from(TAGS_PER_MATCH) {
        return selector_range(writer, name, payloads, 0..=u8::MAX, module);
    }
    let mut ranges = Vec::new();
    for start in (0..=u8::MAX).step_by(usize::from(TAGS_PER_MATCH)) {
        let end = start.saturating_add(TAGS_PER_MATCH.saturating_sub(1));
        if payloads.iter().flat_map(|item| &item.tags).any(|tag| (start..=end).contains(tag)) {
            growth::push(&mut ranges, (start, end), rust::MAX_ITEMS)
                .map_err(RenderError::Growth)?;
        }
    }
    writer.text("    match tag {\n")?;
    for (index, &(start, end)) in ranges.iter().enumerate() {
        let part = selector_module(module, index / SELECTORS_PER_FILE);
        writer.line(format_args!(
            "        {start}..={end} => crate::extrinsic::call::{part}::{name}_from_{start}(tag),\n",
        ))?;
    }
    writer.text("        _ => None,\n    }\n}\n\n")?;
    write_selector_files(encoder, name, payloads, carrier, module, &ranges)
}

/// Emits each group of interval selectors as a distinct bounded file.
fn write_selector_files(
    encoder: &mut Encoder<'_, '_>,
    name: &str,
    payloads: &[Payload],
    carrier: &str,
    module: &str,
    ranges: &[(u8, u8)],
) -> Result<(), RenderError> {
    let dispatch = core::mem::replace(&mut encoder.output, Source::EMPTY);
    let (groups, tail) = ranges.as_chunks::<SELECTORS_PER_FILE>();
    let groups = groups.iter().map(<[_; SELECTORS_PER_FILE]>::as_slice);
    for (index, group) in groups.chain(core::iter::once(tail)).enumerate() {
        if group.is_empty() {
            continue;
        }
        let writer = &mut encoder.output;
        for &(start, end) in group {
            selector_head(writer, &format!("{name}_from_{start}"), "pub(crate) ")?;
            selector_range(writer, name, payloads, start..=end, module)?;
        }
        encoder
            .finish(selector_module(module, index), format!("Tag selection for `{carrier}`."))?;
    }
    encoder.output = dispatch;
    Ok(())
}

/// Names the file holding the selectors for several tag intervals.
fn selector_module(module: &str, group: usize) -> String {
    format!("{module}_selectors{group}")
}

/// Writes the declaration of a selector used by the C union traversal.
fn selector_head(writer: &mut Source, name: &str, visibility: &str) -> Result<(), RenderError> {
    writer.line(format_args!(
        "/// Selects the payload for an admitted C variant tag.\n\
         {visibility}fn {name}(tag: u8) -> Option<crate::extrinsic::call::Payload> {{\n"
    ))
}

/// Writes a selector for the tags in one interval.
fn selector_range(
    writer: &mut Source,
    name: &str,
    payloads: &[Payload],
    range: core::ops::RangeInclusive<u8>,
    module: &str,
) -> Result<(), RenderError> {
    writer.text("    match tag {\n")?;
    for (index, payload) in payloads.iter().enumerate() {
        let tags: Vec<_> = payload.tags.iter().copied().filter(|tag| range.contains(tag)).collect();
        if tags.is_empty() {
            continue;
        }
        let tags = literal::tag_pattern(&tags)?;
        if payload.body == Source::EMPTY {
            writer.line(format_args!(
                "        {tags} => Some(crate::extrinsic::call::Payload::Empty),\n"
            ))?;
        } else {
            let part = payload_module(module, index / PAYLOADS_PER_FILE);
            writer.line(format_args!(
                "        {tags} => Some(crate::extrinsic::call::Payload::Fields(crate::extrinsic::call::{part}::{name}_{index})),\n"
            ))?;
        }
    }
    writer.text("        _ => None,\n    }\n}\n\n")
}
