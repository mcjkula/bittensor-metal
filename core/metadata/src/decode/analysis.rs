//! The analysis after the fill: fixed sizes, zero reachability, static depths and the types an
//! extrinsic reaches.
//!
//! Each pass reads the type tables and writes the summaries, the dense table it uses as work
//! words and the zero-reachability rows.

use crate::decode::census;
use crate::decode::extrinsic::{ExtrinsicHeader, TransactionExtension};
use crate::decode::layout::{Parts, Settled};
use crate::decode::resolve::TypeTables;
use crate::decode::table::{self, SizeClass, TypeSummary};
use crate::depth::{self, Depth};
use crate::registry::sequence::Element as _;
use crate::registry::wire::ViewError;
use crate::registry::{Primitive, TypeId, TypeKind};
use crate::{cast, query};

/// The deepest static depth a type records: one past the nesting limit.
const DEPTH_CAP: u32 = cast::widen_u8_to_u32(depth::MAX_TYPE_NESTING) + 1;

/// The parent count at which a zero-size candidate joins two parents and owns a row.
const JOINED: u32 = 2;

/// The marker of a type an extrinsic reaches.
const ACCESSIBLE: u8 = 0x80;

/// The bits of an accessible marker that hold the depth.
const ACCESSIBLE_DEPTH: u8 = 0x7F;

/// Sentinel marking types not reachable from any zero-indexed root during static-depth analysis.
const UNREACHABLE: u32 = u32::MAX;

/// Bits of a zero-reachability bit-set byte.
const BITS_PER_BYTE: usize = 8;

/// Fills every analysis table of `parts`: the fixed sizes, the zero reachability, the types the
/// extrinsic of `header` reaches, and the extrinsic types in the dense table.
pub(crate) fn initialize(
    parts: &mut Parts<'_>,
    header: &ExtrinsicHeader<'_>,
) -> Result<(), ViewError> {
    initialize_fixed_sizes(parts)?;
    initialize_zero_reachability(parts)?;
    mark_accessible_types(parts, header)?;
    fill_extrinsic_type_dense(parts)
}

/// Finds the fixed encoded size of every type, with an explicit stack in the dense table.
fn initialize_fixed_sizes(parts: &mut Parts<'_>) -> Result<(), ViewError> {
    for root in 0..parts.summaries.len() {
        if read_summary(parts.summaries, root)?.fixed_state == SizeClass::Unvisited {
            size_from(parts, root)?;
        }
    }
    Ok(())
}

/// Runs the fixed-size analysis from the unvisited type `root`, keeping its stack in the dense
/// table.
fn size_from(parts: &mut Parts<'_>, root: usize) -> Result<(), ViewError> {
    let settled = parts.settled;
    write_word(root, 0, parts.dense)?;
    let mut pending: usize = 1;
    // Bound: pushes each type at most once onto `parts.dense` and settles every stack frame.
    while let Some(top) = pending.checked_sub(1) {
        let index = read_word(parts.dense, top)?;
        let mut summary = read_summary(parts.summaries, index)?;
        if summary.fixed_state == SizeClass::Unvisited {
            summary.fixed_state = first_state(&settled.types(parts.summaries), &mut summary);
            write_summary(&summary, index, parts.summaries)?;
        }
        if summary.fixed_state != SizeClass::Visiting {
            pending = top;
            if summary.fixed_state == SizeClass::Variable {
                mark_parent_variable(parts, pending)?;
            }
            continue;
        }
        let child_count = summary.zero_child_count();
        if summary.data2 < cast::widen_u32_to_usize(child_count) {
            pending = visit_next_child(parts, &mut summary, pending)?;
            write_summary(&summary, index, parts.summaries)?;
            continue;
        }
        settle(&settled, parts.summaries, &mut summary, child_count)?;
        write_summary(&summary, index, parts.summaries)?;
        pending = top;
    }
    Ok(())
}

/// Marks the type below the stack top `pending` variable, if there is one.
fn mark_parent_variable(parts: &mut Parts<'_>, pending: usize) -> Result<(), ViewError> {
    let Some(slot) = pending.checked_sub(1) else { return Ok(()) };
    let parent = read_word(parts.dense, slot)?;
    let mut above = read_summary(parts.summaries, parent)?;
    above.fixed_state = SizeClass::Variable;
    write_summary(&above, parent, parts.summaries)
}

/// Visits the next child of the composite, tuple or array `summary`: pushes it when unvisited,
/// or marks `summary` variable when it is on the stack or variable. Returns the stack length.
fn visit_next_child(
    parts: &mut Parts<'_>,
    summary: &mut TypeSummary,
    pending: usize,
) -> Result<usize, ViewError> {
    let next = summary.data2;
    let Ok(next_child) = u32::try_from(next) else { return Err(ViewError::Malformed) };
    let child = parts.settled.types(parts.summaries).fixed_child(summary, next_child)?;
    summary.data2 = next.saturating_add(1);
    match read_summary(parts.summaries, child)?.fixed_state {
        SizeClass::Unvisited => {
            write_word(child, pending, parts.dense)?;
            Ok(pending.saturating_add(1))
        }
        SizeClass::Visiting | SizeClass::Variable => {
            summary.fixed_state = SizeClass::Variable;
            Ok(pending)
        }
        SizeClass::Fixed | SizeClass::ZeroIndexed | SizeClass::Overflow => Ok(pending),
    }
}

/// Gives every zero-sized candidate reached from two parents its row: its static depth, the
/// candidates its value reaches and every type it reaches.
fn initialize_zero_reachability(parts: &mut Parts<'_>) -> Result<(), ViewError> {
    if parts.zero_reachability.is_empty() {
        return Ok(());
    }
    let settled = parts.settled;
    parts.dense.fill([0; table::WORD_BYTES]);
    parts.zero_reachability.fill(0);
    for index in 0..parts.summaries.len() {
        let summary = read_summary(parts.summaries, index)?;
        for child_index in 0..summary.zero_child_count() {
            let child = settled.types(parts.summaries).fixed_child(&summary, child_index)?;
            let parents = word(parts.dense, child)?.saturating_add(1).min(JOINED);
            write_word(cast::widen_u32_to_usize(parents), child, parts.dense)?;
        }
    }
    let mut rows: usize = 0;
    let mut any_zero_indexed = false;
    for index in 0..parts.summaries.len() {
        let mut summary = read_summary(parts.summaries, index)?;
        let empty_array = summary.kind == TypeKind::Array && summary.data0 == 0;
        if summary.zero_candidate() && (word(parts.dense, index)? == JOINED || empty_array) {
            if summary.fixed_state == SizeClass::Fixed && summary.fixed_len() == 0 {
                summary.fixed_state = SizeClass::ZeroIndexed;
                summary.data2 = rows;
                write_summary(&summary, index, parts.summaries)?;
                any_zero_indexed = true;
            }
            rows = rows.saturating_add(1);
        }
    }
    if !any_zero_indexed {
        return Ok(());
    }
    for root in 0..parts.summaries.len() {
        let summary = read_summary(parts.summaries, root)?;
        if summary.fixed_state != SizeClass::ZeroIndexed {
            continue;
        }
        fill_row(&settled, parts, root, summary.data2)?;
    }
    initialize_static_depths(parts)?;
    let stride = zero_row_bytes(settled.type_count);
    for index in 0..parts.summaries.len() {
        let summary = read_summary(parts.summaries, index)?;
        if summary.fixed_state != SizeClass::ZeroIndexed {
            continue;
        }
        let Ok(depth) = u8::try_from(word(parts.dense, index)?) else {
            return Err(ViewError::Malformed);
        };
        let row = row_mut(parts.zero_reachability, summary.data2, stride)?;
        let Some(first) = row.first_mut() else { return Err(ViewError::Malformed) };
        *first = depth;
    }
    Ok(())
}

/// Marks every type an extrinsic reaches, from its call, address, signature and extension types,
/// with its depth below them.
fn mark_accessible_types(
    parts: &mut Parts<'_>,
    header: &ExtrinsicHeader<'_>,
) -> Result<(), ViewError> {
    let settled = parts.settled;
    let mut queued: usize = 0;
    for root in [header.call_ty, header.address_ty, header.signature_ty] {
        enqueue_accessible(parts, root, 0, &mut queued)?;
    }
    for &entry in settled.extension_offsets {
        let offset = cast::widen_u32_to_usize(u32::from_le_bytes(entry));
        let Some(input) = settled.bytes.get(offset..) else { return Err(ViewError::Malformed) };
        let Ok((extension, _)) = TransactionExtension::decode(input, settled.type_count) else {
            return Err(ViewError::Malformed);
        };
        let types = settled.types(parts.summaries);
        for ty in [extension.ty, extension.implicit] {
            if types.zero_sized_at_depth(ty, Depth::ROOT).is_err() {
                return Err(ViewError::Malformed);
            }
        }
        enqueue_accessible(parts, extension.ty, 0, &mut queued)?;
        enqueue_accessible(parts, extension.implicit, 0, &mut queued)?;
    }
    let mut current: usize = 0;
    // Bound: each pass advances `current` by 1 and `queued` never exceeds `parts.dense.len()`.
    while current < queued {
        let index = read_word(parts.dense, current)?;
        let summary = read_summary(parts.summaries, index)?;
        let child_depth = (summary.accessible & ACCESSIBLE_DEPTH).saturating_add(1);
        let Ok(children) = settled.types(&[]).child_types_of(index, &summary) else {
            return Err(ViewError::Malformed);
        };
        for child in children {
            enqueue_accessible(parts, child, child_depth, &mut queued)?;
        }
        current = current.saturating_add(1);
    }
    for index in 0..parts.summaries.len() {
        let mut summary = read_summary(parts.summaries, index)?;
        if summary.accessible == 0 {
            continue;
        }
        let leaf = match summary.kind {
            TypeKind::Primitive | TypeKind::Compact => true,
            TypeKind::Composite | TypeKind::Variant | TypeKind::Tuple => summary.data0 == 0,
            TypeKind::Sequence | TypeKind::Array | TypeKind::BitSequence => false,
        };
        summary.accessible = if leaf { 0 } else { ACCESSIBLE };
        write_summary(&summary, index, parts.summaries)?;
    }
    Ok(())
}

/// Writes each type's rank among the accessible types into the dense table.
fn fill_extrinsic_type_dense(parts: &mut Parts<'_>) -> Result<(), ViewError> {
    let mut rank: usize = 0;
    for index in 0..parts.summaries.len() {
        write_word(rank, index, parts.dense)?;
        if read_summary(parts.summaries, index)?.accessible != 0 {
            rank = rank.saturating_add(1);
        }
    }
    Ok(())
}

/// Returns the bytes of one zero-reachability row for `type_count` types.
pub(crate) const fn zero_row_bytes(type_count: u32) -> usize {
    census::zero_row_bytes(cast::widen_u32_to_usize(type_count))
}

/// Returns the first fixed-size state of an unvisited type, writing the size of a primitive and
/// the depth of a compact into `summary`.
fn first_state(types: &TypeTables<'_>, summary: &mut TypeSummary) -> SizeClass {
    match summary.kind {
        TypeKind::Variant | TypeKind::Sequence | TypeKind::BitSequence => SizeClass::Variable,
        TypeKind::Composite | TypeKind::Tuple | TypeKind::Array => SizeClass::Visiting,
        TypeKind::Primitive => {
            let size = u8::try_from(summary.data0)
                .ok()
                .and_then(Primitive::try_from_index)
                .and_then(Primitive::encoded_len);
            match size {
                Some(size) => {
                    summary.data2 = size;
                    SizeClass::Fixed
                }
                None => SizeClass::Variable,
            }
        }
        TypeKind::Compact => {
            let Ok(resolved) =
                query::resolve_primitive(types, TypeId::new(summary.data0), Depth::ROOT)
            else {
                return SizeClass::Variable;
            };
            if resolved.primitive.is_some() {
                return SizeClass::Variable;
            }
            let Ok(below) = resolved.depth.descend() else { return SizeClass::Variable };
            summary.fixed_depth = depth::MAX_TYPE_NESTING.saturating_sub(below.remaining());
            SizeClass::Fixed
        }
    }
}

/// Sums the fixed sizes of the children of a visited composite, tuple or array, and records the
/// deepest child depth.
fn settle(
    settled: &Settled<'_>,
    summaries: &[[u8; table::TYPE_SUMMARY_BYTES]],
    summary: &mut TypeSummary,
    child_count: u32,
) -> Result<(), ViewError> {
    let types = settled.types(summaries);
    let mut total: usize = 0;
    let mut overflow = false;
    for child_index in 0..child_count {
        let child = read_summary(summaries, types.fixed_child(summary, child_index)?)?;
        let child_depth = u32::from(child.fixed_depth).saturating_add(1).min(DEPTH_CAP);
        let Ok(child_depth) = u8::try_from(child_depth) else { return Err(ViewError::Malformed) };
        summary.fixed_depth = summary.fixed_depth.max(child_depth);
        if child.fixed_state == SizeClass::Overflow {
            overflow = true;
        }
        if !overflow {
            let size = if summary.kind == TypeKind::Array {
                child.fixed_len().checked_mul(cast::widen_u32_to_usize(summary.data0))
            } else {
                total.checked_add(child.fixed_len())
            };
            match size {
                Some(size) => total = size,
                None => {
                    overflow = true;
                    total = 0;
                }
            }
        }
    }
    summary.data2 = total;
    summary.fixed_state = if overflow { SizeClass::Overflow } else { SizeClass::Fixed };
    Ok(())
}

/// Computes the longest chain of children for every type reachable from a zero-indexed root,
/// capped one past the nesting limit, into the dense table.
fn initialize_static_depths(parts: &mut Parts<'_>) -> Result<(), ViewError> {
    let settled = parts.settled;
    parts.dense.fill(UNREACHABLE.to_le_bytes());
    mark_static_depth_candidates(parts)?;
    for _ in 0..DEPTH_CAP {
        let mut changed = false;
        for index in 0..parts.summaries.len() {
            let current = word(parts.dense, index)?;
            if current == UNREACHABLE {
                continue;
            }
            let summary = read_summary(parts.summaries, index)?;
            if matches!(
                summary.kind,
                TypeKind::Primitive | TypeKind::Compact | TypeKind::BitSequence
            ) {
                continue;
            }
            let mut maximum: u32 = 0;
            let Ok(children) = settled.types(parts.summaries).child_types_of(index, &summary)
            else {
                return Err(ViewError::Malformed);
            };
            for child in children {
                let below = word(parts.dense, child.index())?.saturating_add(1).min(DEPTH_CAP);
                maximum = maximum.max(below);
            }
            if current != maximum {
                write_word(cast::widen_u32_to_usize(maximum), index, parts.dense)?;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    Ok(())
}

/// Seeds `parts.dense` for every type appearing in any zero-indexed root's static reachability set:
/// 0 for childless leaf kinds (`Primitive`, `Compact`, `BitSequence`) and `DEPTH_CAP` for others.
fn mark_static_depth_candidates(parts: &mut Parts<'_>) -> Result<(), ViewError> {
    let type_count = parts.summaries.len();
    let width = type_count.div_ceil(BITS_PER_BYTE);
    let stride = zero_row_bytes(parts.settled.type_count);
    let static_start = 1_usize.saturating_add(width);
    for root in 0..type_count {
        let summary = read_summary(parts.summaries, root)?;
        if summary.fixed_state != SizeClass::ZeroIndexed {
            continue;
        }
        let Some(row_start) = summary.data2.checked_mul(stride) else {
            return Err(ViewError::Malformed);
        };
        let Some(row_end) = row_start.checked_add(stride) else {
            return Err(ViewError::Malformed);
        };
        let Some(bits) =
            parts.zero_reachability.get(row_start..row_end).and_then(|row| row.get(static_start..))
        else {
            return Err(ViewError::Malformed);
        };
        let mut byte_index: usize = 0;
        for &byte in bits {
            if byte != 0 {
                seed_static_depth_byte(byte, byte_index, type_count, parts.summaries, parts.dense)?;
            }
            // reason: `byte_index` advances once per byte of `bits`, so it never exceeds `bits.len()`.
            byte_index = byte_index.wrapping_add(1);
        }
    }
    Ok(())
}

/// Seeds `dense` for every set bit in one byte of a zero-indexed root's static reachability
/// bitset.
fn seed_static_depth_byte(
    byte: u8,
    byte_index: usize,
    type_count: usize,
    summaries: &[[u8; table::TYPE_SUMMARY_BYTES]],
    dense: &mut [[u8; table::WORD_BYTES]],
) -> Result<(), ViewError> {
    for bit in 0..BITS_PER_BYTE {
        let Ok(shift) = u32::try_from(bit) else { continue };
        if byte.wrapping_shr(shift) & 1 == 0 {
            continue;
        }
        let index = byte_index.saturating_mul(BITS_PER_BYTE).saturating_add(bit);
        if index >= type_count || word(dense, index)? != UNREACHABLE {
            continue;
        }
        let kind = read_summary(summaries, index)?.kind;
        let is_leaf =
            matches!(kind, TypeKind::Primitive | TypeKind::Compact | TypeKind::BitSequence);
        let initial = if is_leaf { 0 } else { cast::widen_u32_to_usize(DEPTH_CAP) };
        write_word(initial, index, dense)?;
    }
    Ok(())
}

/// Fills the two bit sets of the row `row` of the zero-indexed type `root`.
fn fill_row(
    settled: &Settled<'_>,
    parts: &mut Parts<'_>,
    root: usize,
    row: usize,
) -> Result<(), ViewError> {
    let width = cast::widen_u32_to_usize(settled.type_count).div_ceil(BITS_PER_BYTE);
    let stride = zero_row_bytes(settled.type_count);
    let types = settled.types(parts.summaries);
    let bits = row_mut(parts.zero_reachability, row, stride)?;
    let Some((_, sets)) = bits.split_first_mut() else { return Err(ViewError::Malformed) };
    let Some((value_bits, static_bits)) = sets.split_at_mut_checked(width) else {
        return Err(ViewError::Malformed);
    };
    let mut queued: usize = 0;
    enqueue_indexed(value_bits, parts.dense, root, &mut queued)?;
    let mut current: usize = 0;
    // Bound: each pass advances `current` by 1 and `queued` never exceeds `type_count`.
    while current < queued {
        let parent = types.summary(read_word(parts.dense, current)?)?;
        for child_index in 0..parent.zero_child_count() {
            let child = types.fixed_child(&parent, child_index)?;
            if types.summary(child)?.zero_candidate() {
                enqueue_indexed(value_bits, parts.dense, child, &mut queued)?;
            }
        }
        current = current.saturating_add(1);
    }
    queued = 0;
    enqueue_indexed(static_bits, parts.dense, root, &mut queued)?;
    current = 0;
    // Bound: each pass advances `current` by 1 and `queued` never exceeds `type_count`.
    while current < queued {
        let Ok(children) = types.child_types(read_word(parts.dense, current)?) else {
            return Err(ViewError::Malformed);
        };
        for child in children {
            enqueue_indexed(static_bits, parts.dense, child.index(), &mut queued)?;
        }
        current = current.saturating_add(1);
    }
    Ok(())
}

/// Sets the bit of type `index` in `bits` and queues the type, unless its bit is already set.
fn enqueue_indexed(
    bits: &mut [u8],
    dense: &mut [[u8; table::WORD_BYTES]],
    index: usize,
    queued: &mut usize,
) -> Result<(), ViewError> {
    let Some(byte) = bits.get_mut(index / BITS_PER_BYTE) else { return Err(ViewError::Malformed) };
    let mask = bit_mask(index);
    if *byte & mask != 0 {
        return Ok(());
    }
    *byte |= mask;
    write_word(index, *queued, dense)?;
    *queued = queued.saturating_add(1);
    Ok(())
}

/// Marks `id` accessible at `depth` and queues it, unless it is already marked.
fn enqueue_accessible(
    parts: &mut Parts<'_>,
    id: TypeId,
    depth: u8,
    queued: &mut usize,
) -> Result<(), ViewError> {
    if id.get() >= parts.settled.type_count {
        return Err(ViewError::Malformed);
    }
    let index = id.index();
    let mut summary = read_summary(parts.summaries, index)?;
    if summary.accessible != 0 {
        return Ok(());
    }
    if Depth::try_from_level(depth).is_err() {
        return Err(ViewError::Malformed);
    }
    summary.accessible = ACCESSIBLE | depth;
    write_summary(&summary, index, parts.summaries)?;
    write_word(index, *queued, parts.dense)?;
    *queued = queued.saturating_add(1);
    Ok(())
}

/// Returns the bit of type `index` within its bit-set byte.
fn bit_mask(index: usize) -> u8 {
    let Ok(shift) = u32::try_from(index % BITS_PER_BYTE) else { return 0 };
    1_u8.checked_shl(shift).unwrap_or(0)
}

/// Returns row `row` of the zero-reachability rows.
fn row_mut(rows: &mut [u8], row: usize, stride: usize) -> Result<&mut [u8], ViewError> {
    let Some(start) = row.checked_mul(stride) else { return Err(ViewError::Malformed) };
    let Some(end) = start.checked_add(stride) else { return Err(ViewError::Malformed) };
    let Some(selected) = rows.get_mut(start..end) else { return Err(ViewError::Malformed) };
    Ok(selected)
}

/// Reads the summary of type `index`.
fn read_summary(
    summaries: &[[u8; table::TYPE_SUMMARY_BYTES]],
    index: usize,
) -> Result<TypeSummary, ViewError> {
    let Some(&wire) = summaries.get(index) else { return Err(ViewError::Malformed) };
    TypeSummary::decode(&wire)
}

/// Writes the summary of type `index`.
fn write_summary(
    summary: &TypeSummary,
    index: usize,
    summaries: &mut [[u8; table::TYPE_SUMMARY_BYTES]],
) -> Result<(), ViewError> {
    let Some(slot) = summaries.get_mut(index) else { return Err(ViewError::Malformed) };
    *slot = summary.to_wire();
    Ok(())
}

/// Reads word `index` of the dense table.
fn word(dense: &[[u8; table::WORD_BYTES]], index: usize) -> Result<u32, ViewError> {
    let Some(&wire) = dense.get(index) else { return Err(ViewError::Malformed) };
    Ok(u32::from_le_bytes(wire))
}

/// Reads word `index` of the dense table as an index.
fn read_word(dense: &[[u8; table::WORD_BYTES]], index: usize) -> Result<usize, ViewError> {
    Ok(cast::widen_u32_to_usize(word(dense, index)?))
}

/// Writes `value` into word `index` of the dense table.
fn write_word(
    value: usize,
    index: usize,
    dense: &mut [[u8; table::WORD_BYTES]],
) -> Result<(), ViewError> {
    let Ok(value) = u32::try_from(value) else { return Err(ViewError::Malformed) };
    let Some(slot) = dense.get_mut(index) else { return Err(ViewError::Malformed) };
    *slot = value.to_le_bytes();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enqueue_accessible_accepts_already_visited_type_at_depth_65_and_rejects_unvisited() {
        let mut summaries = [TypeSummary {
            data0: 0,
            data1: 0,
            data2: 0,
            kind: TypeKind::Primitive,
            fixed_depth: 0,
            fixed_state: SizeClass::Unvisited,
            accessible: 0,
        }
        .to_wire(); 2];
        let mut dense = [[0_u8; table::WORD_BYTES]; 2];
        let settled = Settled {
            bytes: &[],
            type_count: 2,
            type_offsets: &[],
            children: &[],
            variant_records: &[],
            variant_children: &[],
            extension_offsets: &[],
        };
        let mut parts = Parts {
            settled,
            summaries: &mut summaries,
            dense: &mut dense,
            zero_reachability: &mut [],
        };
        let mut queued = 0_usize;

        // Visit type 0 at depth 0.
        assert_eq!(enqueue_accessible(&mut parts, TypeId::new(0), 0, &mut queued), Ok(()));
        assert_eq!(queued, 1);

        // Re-visiting type 0 via a back-edge from depth 64 (depth = 65) must succeed.
        assert_eq!(
            enqueue_accessible(
                &mut parts,
                TypeId::new(0),
                depth::MAX_TYPE_NESTING + 1,
                &mut queued
            ),
            Ok(())
        );
        assert_eq!(queued, 1);

        // An unvisited type at depth 65 must still be rejected.
        assert_eq!(
            enqueue_accessible(
                &mut parts,
                TypeId::new(1),
                depth::MAX_TYPE_NESTING + 1,
                &mut queued
            ),
            Err(ViewError::Malformed)
        );
    }
}
