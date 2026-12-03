//! The cursor exports of the outer FRAME event record.

use metadata::decode::open::Metadata;
use metadata::registry::{TypeDef, TypeId};

use crate::growth;
use crate::header::Target;
use crate::header::layout::{Field, FieldType, Struct};
use crate::rust::decode::owned::Records;
use crate::rust::decode::variant::event::borrowed::Borrowed;
use crate::rust::decode::variant::event::geometry::{self, Extent};
use crate::rust::decode::variant::event::{self, Event, EventPayload, Lower};
use crate::rust::decode::variant::scalar;
use crate::rust::import::{Reference, Root};
use crate::rust::source::Package;
use crate::rust::{self, RenderError, naming, sequence};

mod emit;

/// The cursor declarations that return the same event record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cursors {
    /// The frozen cursors that return this record.
    parents: Vec<Parent>,
    /// The admitted phase prefix reader and C mirror.
    phase: scalar::Record,
    /// The admitted counted cursor over the record's topics.
    topics: Borrowed,
    /// The outer tags and their admitted pallet readers.
    pallets: Vec<Pallet>,
}

/// One frozen sequence cursor whose item is the outer event record.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Parent {
    /// The frozen C cursor typedef.
    c_name: String,
    /// The frozen C symbol.
    function: String,
    /// The generated module under the sequence module.
    module: String,
    /// The upstream source of the cursor.
    source: String,
    /// The model index plus one, as encoded by the cursor producer.
    tag: u32,
}

const _: () = assert!(size_of::<Parent>() == 104, "the cursor names, source and tag");

/// One alternative of the runtime's event enum.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Pallet {
    /// The SCALE tag of the outer variant.
    tag: u8,
    /// The frozen arm's field name.
    field: String,
    /// The native prefix reader of the pallet event.
    reader: Reference,
    /// The matching C representation.
    mirror: Reference,
    /// The C arm's size at each pointer width.
    size: Extent,
    /// The C arm's alignment at each pointer width.
    align: Extent,
}

const _: () = assert!(size_of::<Pallet>() == 112, "the pallet tag, reader, mirror and layout");

impl Cursors {
    /// Counts the C exports that advance over an outer record.
    pub fn count(&self) -> usize {
        self.parents.len()
    }

    /// Returns the C export function names emitted for outer event cursors.
    pub(crate) fn functions(&self) -> impl Iterator<Item = &str> {
        self.parents.iter().map(|parent| parent.function.as_str())
    }

    /// Reports whether the record borrows this sequence's cursor.
    pub(crate) fn borrows(&self, name: &str) -> bool {
        self.topics.c_name() == name
    }

    /// Writes the shared C record and both frozen cursor exports.
    pub(crate) fn write_exports(&self, package: &mut Package) -> Result<(), RenderError> {
        emit::write_exports(self, package)
    }
}

/// Admits cursors that share a FRAME record and whose pallet alternatives all have readers.
pub(crate) fn lower(
    lower: &Lower<'_, '_>,
    metadata: &Metadata<'_>,
    target: &Target<'_>,
    events: &[Event],
    owned: &Records,
) -> Result<Option<Cursors>, RenderError> {
    let record = lower.views.iter().find(|view| {
        view.type_id
            .and_then(|id| lower.model.type_by_id(id))
            .is_some_and(|ty| ty.path == [b"frame_system".as_slice(), b"EventRecord"])
    });
    let Some(record) = record else { return Ok(None) };
    let parents = parents(lower, target, record)?;
    if parents.is_empty() {
        return Ok(None);
    }
    let [phase, event, topics] = record.fields.as_slice() else { return Ok(None) };
    let Some(phase) = named_view(lower, phase, "phase") else { return Ok(None) };
    let Some(event) = named_view(lower, event, "event") else { return Ok(None) };
    let Some(topics) = named_view(lower, topics, "topics") else { return Ok(None) };
    let topics_id = topics.type_id.ok_or(RenderError::Malformed)?;
    let outer = metadata.runtime_items().map_err(|_failure| RenderError::Malformed)?.outer.event;
    if event.type_id != Some(outer) {
        return Ok(None);
    }
    let Some(phase) = owned.scalar(&phase.name) else { return Ok(None) };
    let Some(topics) =
        Borrowed::lower(lower.model, lower.views, lower.sequences, &topics.name, topics_id)?
    else {
        return Ok(None);
    };
    let Some(pallets) = pallets(lower, event, outer, events)? else { return Ok(None) };
    Ok(Some(Cursors { parents, phase: phase.clone(), topics, pallets }))
}

/// Finds the frozen named declaration for a record field.
fn named_view<'source>(
    lower: &Lower<'source, '_>,
    field: &Field,
    name: &str,
) -> Option<&'source Struct> {
    let FieldType::Named(ty) = &field.ty else { return None };
    if field.name != name || field.array_len.is_some() {
        return None;
    }
    lower.views.iter().find(|view| view.name == *ty)
}

/// Finds every cursor whose counted item is this exact declaration.
fn parents(
    lower: &Lower<'_, '_>,
    target: &Target<'_>,
    record: &Struct,
) -> Result<Vec<Parent>, RenderError> {
    let mut parents = Vec::new();
    for cursor in lower.views {
        let Some(view) = &cursor.view else { continue };
        if view.item_value_type.as_deref() != Some(record.name.as_str()) {
            continue;
        }
        let id = cursor.type_id.ok_or(RenderError::Malformed)?;
        let ty = lower.model.require(id).map_err(RenderError::Model)?;
        let TypeDef::Sequence(child) = ty.source.type_def else { continue };
        let owner =
            lower.model.path_owner(child).map(|owner| owner.value.source.type_id).unwrap_or(child);
        if Some(owner) != record.type_id {
            continue;
        }
        let tag = sequence::tag(cursor.type_index.ok_or(RenderError::Malformed)?)?;
        let function = &view.next_function;
        let stem = function
            .strip_prefix(target.runtime_name.file_stem.as_str())
            .and_then(|name| name.strip_prefix('_'))
            .and_then(|name| name.strip_suffix("_cursor_next"))
            .ok_or(RenderError::Malformed)?;
        let parent = Parent {
            c_name: cursor.name.clone(),
            function: function.clone(),
            module: naming::module_name(stem.as_bytes())?,
            source: cursor.source.clone(),
            tag,
        };
        growth::push(&mut parents, parent, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
    }
    Ok(parents)
}

/// Matches each outer discriminant and frozen alternative to its pallet decoder.
fn pallets(
    lower: &Lower<'_, '_>,
    event: &Struct,
    outer: TypeId,
    events: &[Event],
) -> Result<Option<Vec<Pallet>>, RenderError> {
    let TypeDef::Variant(variants) =
        lower.model.require(outer).map_err(RenderError::Model)?.source.type_def
    else {
        return Ok(None);
    };
    let Some(arms) = event::alternatives(event) else { return Ok(None) };
    if arms.len() != crate::cast::widen_u32_to_usize(variants.len()) || arms.is_empty() {
        return Ok(None);
    }
    let mut pallets = Vec::new();
    // reason: the frozen union has one C arm for each metadata variant in order.
    for (arm, variant) in arms.iter().zip(variants.iter()) {
        let variant = variant.map_err(|_failure| RenderError::Malformed)?;
        let mut fields = variant.fields.iter();
        let (Some(field), None) = (fields.next(), fields.next()) else { return Ok(None) };
        let field = field.map_err(|_failure| RenderError::Malformed)?;
        let FieldType::Fields(members) = &arm.ty else { return Ok(None) };
        let [member] = members.as_slice() else { return Ok(None) };
        let FieldType::Named(name) = &member.ty else { return Ok(None) };
        let Some(pallet) =
            events.iter().find(|pallet| pallet.id == field.ty && pallet.output.ty == *name)
        else {
            return Ok(None);
        };
        let array_arm = arm.array_len.is_some() || member.array_len.is_some();
        if arm.source.as_deref() != Some(naming::text(variant.name).as_str())
            || array_arm
            || member.name != "value"
        {
            return Ok(None);
        }
        let pallet = pallet_arm(pallet, arm, variant.index)?;
        growth::push(&mut pallets, pallet, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
    }
    Ok(Some(pallets))
}

/// Names the existing reader and mirror, and sizes the matching union arm.
fn pallet_arm(event: &Event, arm: &Field, tag: u8) -> Result<Pallet, RenderError> {
    let ((root, name), (size, align)) = match &event.payload {
        EventPayload::Shared(payload) => {
            ((Root::Interface, "Event"), (payload.size, payload.align))
        }
        EventPayload::Distinct(payloads) => {
            ((Root::Local, "EventRecord"), geometry::union_extent(payloads)?)
        }
    };
    Ok(Pallet {
        tag,
        field: naming::field_name(arm.name.as_bytes())?,
        reader: event.reference(Root::Interface, "read"),
        mirror: event.reference(root, name),
        size: size.add(align)?,
        align,
    })
}
