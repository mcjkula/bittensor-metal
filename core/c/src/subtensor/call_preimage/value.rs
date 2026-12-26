//! The value cursor over a relation's containing call or preimage: its start, its steps and
//! the admission of its state.

use core::ptr::NonNull;

use metadata::proof::verify::LeafView;
use metadata::registry::TypeId;

use crate::admission;
use crate::metadata::node::{CursorNode, CursorNodeMutSlice, UninitCursorNode};
use crate::metadata::walk::{self, StepAction};
use crate::range::{Extent, Separated};
use crate::slice::{self, MutSlice};
use crate::status::Status;
use crate::subtensor::call_preimage::{
    self, AdmittedRelation, CallPreimageRelation, CallPreimageValueCursor, PreimageValueWalk,
    RelationReference,
};

/// Starts a value cursor over a relation's call.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_call_preimage_relation_containing_call_value_cursor_init`].
pub(crate) unsafe fn cursor_init(
    relation: Option<NonNull<CallPreimageRelation>>,
    out_cursor: Option<NonNull<CallPreimageValueCursor>>,
    source: u32,
) -> Result<(), Status> {
    let carrier = slice::aligned(relation).map_err(Status::pointer)?;
    // SAFETY: the carrier is aligned and readable; every field takes every bit pattern.
    let state = unsafe { carrier.cast::<RelationReference>().read() };
    // SAFETY: the caller guarantees a relation the cursor wrote.
    let (admitted_relation, _) = unsafe {
        call_preimage::admit_state_slices(
            state,
            &[Extent::pointee(out_cursor)],
            &[Extent::pointee(relation)],
        )
    }?;
    // SAFETY: the signing transaction is admitted and its buffers stay as init left them.
    let (type_id, call) = unsafe { start_parts(&admitted_relation, source) }?;
    let output = slice::aligned(out_cursor).map_err(Status::pointer)?;
    // SAFETY: `aligned` checked the carrier's alignment, which the state's does not exceed, and
    // its extent, which holds the state; the caller guarantees it is writable.
    unsafe { PreimageValueWalk::write_start(output, &state, source, call, type_id) };
    Ok(())
}

/// The root type and bytes at the start of the call `source` names of an admitted relation.
///
/// # Safety
///
/// The signing transaction and the preimages stay as the init export left them.
unsafe fn start_parts<'call>(
    admitted_relation: &AdmittedRelation,
    source: u32,
) -> Result<(TypeId, &'call [u8]), Status> {
    let found = &admitted_relation.relation;
    if source == call_preimage::CONTAINING_CALL {
        // SAFETY: the caller's guarantee passes on.
        let root_call = unsafe { admission::input(admitted_relation.signing.call()) }?;
        let call =
            found.containing_call(root_call).map_err(|_unreadable| Status::InvalidArgument)?;
        return Ok((admitted_relation.signing.call_ty(), call));
    }
    // SAFETY: `admit_state_slices` already admitted every retained preimage handle via
    // `separate_preimages`.
    let bound = unsafe { admitted_relation.signing.preimage_admitted(found) }
        .map_err(|_unreadable| Status::InvalidArgument)?;
    let encoded_slice = bound.encoded();
    if isize::try_from(encoded_slice.len).is_err() {
        return Err(Status::InvalidArgument);
    }
    let encoded = if encoded_slice.len == 0 {
        &[]
    } else {
        // SAFETY: `separate_preimages` verified `encoded_slice.ptr` is non-null and
        // `ptr + len` does not overflow; `len <= isize::MAX`, and the caller guarantees the bytes
        // stay readable and unchanged.
        unsafe { core::slice::from_raw_parts(encoded_slice.ptr, encoded_slice.len) }
    };
    Ok((bound.root_type_id(), encoded))
}

const _: () = assert!(
    align_of::<CallPreimageValueCursor>() == size_of::<u64>(),
    "CallPreimageValueCursor is 8-byte aligned"
);

/// Steps a value cursor to its next node.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_call_preimage_value_cursor_next`].
pub(crate) unsafe fn next(
    cursor: Option<NonNull<CallPreimageValueCursor>>,
    out_node: Option<NonNull<CursorNode>>,
    out_has_value: Option<NonNull<u8>>,
) -> Result<(), Status> {
    // SAFETY: the caller's guarantees pass on unchanged.
    unsafe {
        walk::cursor_next(
            cursor.map(NonNull::cast),
            size_of::<CallPreimageValueCursor>(),
            out_node,
            out_has_value,
            step_preimage,
        )
    }
}

/// Steps a value cursor over up to the scratch's nodes.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_call_preimage_value_cursor_next_many`].
pub(crate) unsafe fn next_many(
    cursor: Option<NonNull<CallPreimageValueCursor>>,
    scratch: CursorNodeMutSlice,
    out_written: Option<NonNull<usize>>,
    out_done: Option<NonNull<u8>>,
) -> Result<(), Status> {
    // SAFETY: the caller's guarantees pass on unchanged.
    unsafe {
        walk::cursor_next_many(
            cursor.map(NonNull::cast),
            size_of::<CallPreimageValueCursor>(),
            scratch,
            out_written,
            out_done,
            step_preimage_many,
        )
    }
}

/// Skips the children of a value cursor's last node.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_call_preimage_value_cursor_skip`].
pub(crate) unsafe fn skip(
    cursor: Option<NonNull<CallPreimageValueCursor>>,
    out_skipped: Option<NonNull<u8>>,
) -> Result<(), Status> {
    // SAFETY: the caller's guarantees pass on unchanged.
    unsafe {
        walk::cursor_skip(
            cursor.map(NonNull::cast),
            size_of::<CallPreimageValueCursor>(),
            out_skipped,
            step_preimage,
        )
    }
}

/// Validates that `state` matches the relation's call and returns the compact leaf resolver and
/// call bytes out of line so `step_preimage` and `step_preimage_many` share one copy.
///
/// # Safety
///
/// The signing transaction and its buffers stay as init left them.
// reason: collapses target resolution across 3 exports (`next`, `skip`, and `next_many`), saving
// 1 KB in `module/subtensor` on Cortex-M33.
#[inline(never)]
unsafe fn walk_target<'call>(
    state: &PreimageValueWalk,
    admitted_relation: &AdmittedRelation,
) -> Result<(LeafView<'call>, &'call [u8]), Status> {
    let found = &admitted_relation.relation;
    // A relation whose containing call no longer reads is refused for either source.
    // SAFETY: the caller's guarantee passes on.
    let root_call = unsafe { admission::input(admitted_relation.signing.call()) }?;
    let containing =
        found.containing_call(root_call).map_err(|_unreadable| Status::InvalidArgument)?;
    if state.source == call_preimage::CONTAINING_CALL {
        if containing.as_ptr() != state.call || containing.len() != state.call_len {
            return Err(Status::InvalidArgument);
        }
        // SAFETY: the caller's guarantee passes on.
        let leaf_view = unsafe { admitted_relation.signing.leaf_view() }?;
        Ok((leaf_view, containing))
    } else {
        // SAFETY: `admit_walk` already separated and validated `found`'s preimage buffers.
        let bound = unsafe { admitted_relation.signing.preimage_admitted(found) }
            .map_err(|_unreadable| Status::InvalidArgument)?;
        // SAFETY: as above.
        let call = unsafe { admission::input(bound.encoded()) }?;
        if call.as_ptr() != state.call || call.len() != state.call_len {
            return Err(Status::InvalidArgument);
        }
        // SAFETY: as above.
        let leaf_view = unsafe { bound.leaf_view() }?;
        Ok((leaf_view, call))
    }
}

/// Admits a call-preimage value cursor and executes `action`.
///
/// # Safety
///
/// `carrier` is aligned for [`CallPreimageValueCursor`] and readable; `writable` lists every
/// writable buffer.
unsafe fn step_preimage(
    carrier: NonNull<u8>,
    writable: &[Extent],
    action: StepAction,
) -> Result<bool, Status> {
    let carrier = carrier.cast::<CallPreimageValueCursor>();
    // SAFETY: the caller's guarantees pass on.
    let (admitted_relation, _) = unsafe { admit_walk(carrier, writable) }?;
    let mut walk_ptr = carrier.cast::<PreimageValueWalk>();
    // SAFETY: the carrier is admitted aligned, writable and exclusively lent for this call.
    let state = unsafe { walk_ptr.as_mut() };
    // SAFETY: the signing transaction stays as init left it.
    let (leaf_view, call) = unsafe { walk_target(state, &admitted_relation) }?;
    let output = action.take(&mut state.progress, &leaf_view, call).map_err(walk::status)?;
    state.clear_tail();
    Ok(output)
}

/// Admits a call-preimage value cursor and advances a batch into `nodes`.
///
/// # Safety
///
/// As [`step_preimage`].
unsafe fn step_preimage_many(
    carrier: NonNull<u8>,
    writable: &[Extent],
    nodes: MutSlice,
) -> Result<(usize, bool), Status> {
    let carrier = carrier.cast::<CallPreimageValueCursor>();
    // SAFETY: the caller's guarantees pass on.
    let (admitted_relation, separated) = unsafe { admit_walk(carrier, writable) }?;
    // SAFETY: `staging` validated alignment and extent; `separated` proves exclusive access.
    let slots = unsafe { UninitCursorNode::slice_from_staging(nodes, separated) }?;
    let mut walk_ptr = carrier.cast::<PreimageValueWalk>();
    // SAFETY: the carrier is admitted aligned, writable and exclusively lent for this call.
    let state = unsafe { walk_ptr.as_mut() };
    // SAFETY: the signing transaction stays as init left it.
    let (leaf_view, call) = unsafe { walk_target(state, &admitted_relation) }?;
    let batch = state
        .progress
        .next_nodes(
            &leaf_view,
            call,
            |node, slot| {
                slot.replace(&node);
            },
            slots,
        )
        .map_err(walk::status)?;
    state.clear_tail();
    Ok((batch.written, batch.done))
}

/// Admits the relation the state of a value cursor carrier holds with the writable buffers of a
/// call; any other tag or source is an invalid argument.
///
/// # Safety
///
/// `carrier` is aligned and readable; the signing transaction its state holds is null or one
/// the init export wrote.
// reason: 1 slice implementation replaces 3 const-generic copies on Cortex-M33.
#[inline(never)]
unsafe fn admit_walk(
    carrier: NonNull<CallPreimageValueCursor>,
    writable: &[Extent],
) -> Result<(AdmittedRelation, Separated), Status> {
    // SAFETY: the carrier is admitted aligned and readable; every field of the state takes
    // every bit pattern, and no other reference to it is live.
    let state = unsafe { carrier.cast::<PreimageValueWalk>().as_ref() };
    if state.tag != call_preimage::VALUE_TAG
        || (state.source != call_preimage::CONTAINING_CALL
            && state.source != call_preimage::PREIMAGE_CALL)
    {
        return Err(Status::InvalidArgument);
    }
    let relation = state.relation();
    // SAFETY: the caller's guarantees pass on.
    unsafe { call_preimage::admit_state_slices(relation, writable, &[]) }
}
