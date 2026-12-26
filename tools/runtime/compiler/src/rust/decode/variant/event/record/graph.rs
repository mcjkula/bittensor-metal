//! Automatic structural field-group partitioning for large decoded composites.

use core::mem;

use crate::growth;
use crate::rust::decode::variant::event::geometry::Extent;
use crate::rust::decode::variant::event::payload::{self, Payload};
use crate::rust::decode::variant::event::record::Record;
use crate::rust::layout::Layouts;
use crate::rust::naming::{self, ItemPath};
use crate::rust::{self, RenderError};

/// Maximum fields in a single decoded record before structural partitioning splits its readers
/// and C projections to stay under the function line limit.
const MAX_RECORD_FIELDS: usize = 24;

/// Target number of fields per structural group when partitioning a large record.
const TARGET_GROUP_FIELDS: usize = 12;

/// Keeps the readers and C projections below the function line budget at naturally aligned
/// field boundaries, preserving exact C offsets and alignment on both pointer widths.
pub(crate) fn partition(record: &mut Record, layouts: &Layouts) -> Result<(), RenderError> {
    let total_fields = record.payload.fields.len();
    if total_fields <= MAX_RECORD_FIELDS {
        return Ok(());
    }

    let size = record.payload.size;
    let align = record.payload.align;

    let mut starts =
        growth::with_room(total_fields, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
    let mut cursor = Extent::ZERO;
    for field in &record.payload.fields {
        let start = cursor.add(field.padding())?;
        growth::push(&mut starts, start, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
        let (field_size, _) = field.layout(layouts)?;
        cursor = start.add(field_size)?;
    }

    let mut boundaries = vec![0_usize];
    let mut last_start: usize = 0;
    for index in 1..total_fields {
        if index.saturating_sub(last_start) >= TARGET_GROUP_FIELDS
            && let Some(&offset) = starts.get(index)
            && offset.is_aligned(align)
        {
            growth::push(&mut boundaries, index, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
            last_start = index;
        }
    }
    if boundaries.len() < 2 {
        return Ok(());
    }

    let mut fields = mem::take(&mut record.payload.fields).into_iter();
    let mut groups = Payload { fields: Vec::new(), size: Extent::ZERO, align };
    let mut original_end = Extent::ZERO;

    for (group_index, &boundary_index) in boundaries.iter().enumerate() {
        let next_index =
            boundaries.get(group_index.saturating_add(1)).copied().unwrap_or(total_fields);
        let count = next_index.checked_sub(boundary_index).ok_or(RenderError::Malformed)?;
        let start = *starts.get(boundary_index).ok_or(RenderError::Malformed)?;
        let mut group = growth::with_room(count, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
        for member in fields.by_ref().take(count) {
            growth::push(&mut group, member, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
        }
        let member = payload::group(group, layouts)?;
        original_end = start.add(member.size)?;
        let field_name = format!("group_{group_index}");
        let type_name = format!("Group{group_index}");
        append(record, &mut groups, start, &field_name, &type_name, member)?;
    }
    let total = size.round(align)?;
    let nested = groups.size.round(align)?;
    if !fields.as_slice().is_empty() || original_end != size || nested != total {
        return Err(RenderError::Malformed);
    }
    record.payload = groups;
    Ok(())
}

/// Adds the nested representation only when it preserves all the frozen offsets.
fn append(
    record: &Record,
    parent: &mut Payload,
    start: Extent,
    field: &str,
    name: &str,
    group: Payload,
) -> Result<(), RenderError> {
    if !start.is_aligned(group.align) {
        return Err(RenderError::Malformed);
    }
    let padding = start.subtract(parent.size)?;
    parent.size = start.add(group.size.round(group.align)?)?;
    let mut module = record.item.module.clone();
    let owner_segment = naming::module_name(record.item.name.as_bytes())?;
    if module.last() != Some(&owner_segment) {
        growth::push(&mut module, owner_segment, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
    }
    growth::push(&mut module, naming::module_name(field.as_bytes())?, rust::MAX_ITEMS)
        .map_err(RenderError::Growth)?;
    let item = ItemPath { module, name: String::from(name) };
    let nested = Record {
        item,
        source: format!("{}.{field}", record.source),
        mirror: format!("{name}Record"),
        payload: group,
    };
    growth::push(&mut parent.fields, payload::group_field(field, padding, nested), rust::MAX_ITEMS)
        .map_err(RenderError::Growth)
}
