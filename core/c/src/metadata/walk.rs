//! The value cursor a caller stores, admitted for one step.
//!
//! The cursor walks a value of a metadata handle, a part of a proof transaction or a proof
//! value, as the tag at its start names, and takes the same steps over each.

use core::ptr::NonNull;

use bittensor_metadata::cursor::CursorError;
use bittensor_metadata::cursor::progress::Progress;
use bittensor_metadata::proof::verify::LeafView;
use bittensor_metadata::value::Resolver;

use crate::admission;
use crate::metadata::cursor::{
    self, MetadataValueWalk, ProofTransactionValueWalk, ProofValueWalk, ValueCursor, ValueCursorTag,
};
use crate::metadata::handle::{
    AdmittedMetadata, AdmittedProofTransaction, AdmittedProofValueCursor,
};
use crate::metadata::node::{CursorNode, CursorNodeMutSlice, NodeSlot, UninitCursorNode};
use crate::metadata::{proof_transaction, proof_value, query};
use crate::range::{Extent, Range, Separated};
use crate::slice::{self, MutSlice, Slice};
use crate::status::Status;

/// One step of a value cursor, taken in place on the cursor's progress over whichever registry it
/// reads.
#[derive(Debug, Clone, Copy)]
pub(crate) enum StepAction {
    /// Writes the next node, or the empty node after exhaustion, to the admitted destination.
    Next(NonNull<CursorNode>),
    /// Skips the children of the last node.
    Skip,
}

/// A value cursor over a metadata handle's value, admitted with its handle; its state stays in
/// the carrier.
#[derive(Debug)]
pub(crate) struct AdmittedMetadataWalk {
    /// The metadata handle.
    bound: AdmittedMetadata,
}

/// A value cursor over a part of a proof transaction, admitted with its handle; its state stays
/// in the carrier.
#[derive(Debug)]
pub(crate) struct AdmittedTransactionWalk {
    /// The proof transaction handle.
    bound: AdmittedProofTransaction,
}

/// A value cursor over a proof value, admitted with its handle; its state stays in the carrier.
#[derive(Debug)]
pub(crate) struct AdmittedProofValueWalk {
    /// The proof value handle.
    bound: AdmittedProofValueCursor,
}

/// A value cursor a step admitted, as its tag names.
#[derive(Debug)]
pub(crate) enum AdmittedWalk {
    /// Over a metadata handle's value.
    Metadata(AdmittedMetadataWalk),
    /// Over a part of a proof transaction.
    Transaction(AdmittedTransactionWalk),
    /// Over a proof value.
    ProofValue(AdmittedProofValueWalk),
}

impl StepAction {
    /// Returns a step that writes to `destination`.
    ///
    /// # Safety
    ///
    /// The destination is aligned and writable for one node. Before taking the step, the
    /// caller must admit it separated from the cursor and every other buffer of the call.
    pub(crate) const unsafe fn next(destination: NonNull<CursorNode>) -> Self {
        Self::Next(destination)
    }

    /// Takes the step in place; a failed step leaves `progress` as it was.
    ///
    /// # Errors
    ///
    /// The C status of the core cursor's step failure.
    pub(crate) fn take<'bytes, R: Resolver<'bytes>>(
        self,
        progress: &mut Progress,
        resolver: &'bytes R,
        source: &'bytes [u8],
    ) -> Result<bool, Status> {
        let outcome = match self {
            Self::Next(destination) => {
                // SAFETY: the constructor's caller guarantees an aligned, writable, separated
                // destination.
                let mut slot = unsafe { NodeSlot::new(destination) };
                progress.next_node_into(resolver, source, &mut slot, NodeSlot::write)
            }
            Self::Skip => progress.skip(resolver, source),
        };
        outcome.map_err(status)
    }

    /// Takes the step in place over a verified proof [`LeafView`], shared by all 5 proof-backed
    /// cursor owners so `NodeSlot` setup and status mapping are emitted once.
    // reason: 1 non-inlined wrapper serves all 5 LeafView cursor owners on Cortex-M33.
    #[inline(never)]
    pub(crate) fn take_leaf<'bytes>(
        self,
        progress: &mut Progress,
        resolver: &'bytes LeafView<'bytes>,
        source: &'bytes [u8],
    ) -> Result<bool, Status> {
        self.take(progress, resolver, source)
    }
}

/// Advances a batch directly into caller staging `nodes` over a concrete [`Resolver`].
///
/// # Safety
///
/// `nodes` came from [`staging`] and `separated` proves exclusive access for the call.
unsafe fn next_many_staging<'bytes, R: Resolver<'bytes>>(
    progress: &mut Progress,
    resolver: &'bytes R,
    source: &'bytes [u8],
    nodes: MutSlice,
    separated: Separated,
) -> Result<(usize, bool), Status> {
    // SAFETY: `staging` validated alignment and extent; `separated` proves exclusive access.
    let slots = unsafe { UninitCursorNode::slice_from_staging(nodes, separated) }?;
    let batch = progress
        .next_nodes(
            resolver,
            source,
            |node, slot| {
                slot.replace(&node);
            },
            slots,
        )
        .map_err(status)?;
    Ok((batch.written, batch.done))
}

/// Advances a batch directly into caller staging `nodes` over a verified proof [`LeafView`],
/// shared by all 5 proof-backed cursor owners.
///
/// # Safety
///
/// As [`next_many_staging`].
// reason: 1 non-inlined wrapper serves all 5 LeafView cursor owners on Cortex-M33.
#[inline(never)]
pub(crate) unsafe fn next_many_leaf<'bytes>(
    progress: &mut Progress,
    resolver: &'bytes LeafView<'bytes>,
    source: &'bytes [u8],
    nodes: MutSlice,
    separated: Separated,
) -> Result<(usize, bool), Status> {
    // SAFETY: caller's guarantees pass on unchanged.
    unsafe { next_many_staging(progress, resolver, source, nodes, separated) }
}

/// Admits non-empty node scratch and returns its bytes: empty scratch, a null pointer and a range
/// past the last address are invalid arguments, and a misaligned pointer a misaligned buffer.
pub(crate) fn staging(scratch: CursorNodeMutSlice) -> Result<MutSlice, Status> {
    if scratch.len == 0 || scratch.ptr.is_null() {
        return Err(Status::InvalidArgument);
    }
    if !scratch.ptr.is_aligned() {
        return Err(Status::MisalignedBuffer);
    }
    let Some(len) = scratch.len.checked_mul(size_of::<CursorNode>()) else {
        return Err(Status::InvalidArgument);
    };
    let bytes = MutSlice { ptr: scratch.ptr.cast(), len };
    match bytes.extent().range() {
        Ok(_) => Ok(bytes),
        Err(failure) => Err(Status::extent(failure)),
    }
}

/// Admits an 8-byte aligned [`ValueCursor`] carrier.
fn admit_carrier(cursor: Option<NonNull<ValueCursor>>) -> Result<NonNull<ValueCursor>, Status> {
    let pointer = cursor.ok_or(Status::InvalidArgument)?;
    if !pointer.addr().get().is_multiple_of(8) {
        return Err(Status::MisalignedBuffer);
    }
    if Range::try_new(pointer.addr().get(), size_of::<ValueCursor>()).is_err() {
        return Err(Status::InvalidArgument);
    }
    Ok(pointer)
}

/// Shared single-node step driver for every [`ValueCursor`] owner.
///
/// # Safety
///
/// `cursor`, when not null and aligned, addresses a [`ValueCursor`] an init export wrote;
/// `out_node` and `out_has_value`, when not null, are valid for writes.
// reason: 1 shared step helper drives every value cursor owner on Cortex-M33.
#[inline(never)]
pub(crate) unsafe fn cursor_next(
    cursor: Option<NonNull<ValueCursor>>,
    out_node: Option<NonNull<CursorNode>>,
    out_has_value: Option<NonNull<u8>>,
) -> Result<(), Status> {
    let carrier = admit_carrier(cursor)?;
    let node_out = slice::aligned(out_node).map_err(Status::pointer)?;
    let has_value = admission::admitted(out_has_value)?;
    let writable =
        [Extent::pointee(Some(carrier)), Extent::pointee(out_node), Extent::pointee(out_has_value)];
    // SAFETY: `node_out` is aligned and writable; `step_any` separates `writable` before writing.
    let action = unsafe { StepAction::next(node_out) };
    // SAFETY: the caller guarantees a live cursor and its unchanged inputs.
    let found = unsafe { step_any(carrier, &writable, action) }?;
    // SAFETY: admission separated the flag from all other buffers.
    unsafe { admission::put(has_value, u8::from(found)) };
    Ok(())
}

/// Shared batch step driver for every [`ValueCursor`] owner.
///
/// # Safety
///
/// `cursor`, when not null and aligned, addresses a [`ValueCursor`] an init export wrote;
/// `scratch`, `out_written` and `out_finished` are valid for writes.
// reason: 1 shared batch helper drives every value cursor owner on Cortex-M33.
#[inline(never)]
pub(crate) unsafe fn cursor_next_many(
    cursor: Option<NonNull<ValueCursor>>,
    scratch: CursorNodeMutSlice,
    out_written: Option<NonNull<usize>>,
    out_finished: Option<NonNull<u8>>,
) -> Result<(), Status> {
    let carrier = admit_carrier(cursor)?;
    let nodes = staging(scratch)?;
    let written = admission::admitted(out_written)?;
    let finished = admission::admitted(out_finished)?;
    // SAFETY: `carrier`, `nodes`, `written` and `finished` are admitted; `step_any_many` separates them.
    unsafe { cursor_next_many_admitted(carrier, nodes, written, finished) }
}

/// Runs the admitted batch step out of line so early pointer/staging rejections stay within the
/// Cortex-M33 stack frame budget.
///
/// # Safety
///
/// `carrier`, `nodes`, `written` and `finished` are admitted pointers.
// reason: keeps `[Extent; 4]` off early-rejection calls on Cortex-M33 (PR2).
#[inline(never)]
unsafe fn cursor_next_many_admitted(
    carrier: NonNull<ValueCursor>,
    nodes: MutSlice,
    written: NonNull<usize>,
    finished: NonNull<u8>,
) -> Result<(), Status> {
    let writable = [
        Extent::pointee(Some(carrier)),
        nodes.extent(),
        Extent::pointee(Some(written)),
        Extent::pointee(Some(finished)),
    ];
    // SAFETY: the caller guarantees a live cursor and valid outputs.
    let (count, complete) = unsafe { step_any_many(carrier, &writable, nodes) }?;
    // SAFETY: the out-parameters are admitted and separated from every buffer.
    unsafe { admission::put(written, count) };
    // SAFETY: as above.
    unsafe { admission::put(finished, u8::from(complete)) };
    Ok(())
}

/// Shared skip driver for every [`ValueCursor`] owner.
///
/// # Safety
///
/// `cursor`, when not null and aligned, addresses a [`ValueCursor`] an init export wrote;
/// `out_skipped`, when not null, is valid for a write.
// reason: 1 shared skip helper drives every value cursor owner on Cortex-M33.
#[inline(never)]
pub(crate) unsafe fn cursor_skip(
    cursor: Option<NonNull<ValueCursor>>,
    out_skipped: Option<NonNull<u8>>,
) -> Result<(), Status> {
    let carrier = admit_carrier(cursor)?;
    let skipped = admission::admitted(out_skipped)?;
    let writable = [Extent::pointee(Some(carrier)), Extent::pointee(out_skipped)];
    // SAFETY: the caller guarantees a live cursor and its unchanged inputs.
    let had_children = unsafe { step_any(carrier, &writable, StepAction::Skip) }?;
    // SAFETY: the out-parameter is admitted and separated from every buffer.
    unsafe { admission::put(skipped, u8::from(had_children)) };
    Ok(())
}

/// Dispatches one [`StepAction`] by the cursor tag at the start of `carrier`.
///
/// # Safety
///
/// `carrier` is aligned for [`ValueCursor`] and readable; `writable` lists every writable buffer.
unsafe fn step_any(
    carrier: NonNull<ValueCursor>,
    writable: &[Extent],
    action: StepAction,
) -> Result<bool, Status> {
    // SAFETY: the carrier is admitted aligned and readable, and every bit pattern is a tag.
    let tag = unsafe { carrier.cast::<ValueCursorTag>().read() };
    match tag.value() {
        cursor::METADATA_VALUE_TAG
        | cursor::PROOF_TRANSACTION_VALUE_TAG
        | cursor::PROOF_VALUE_VALUE_TAG => {
            // SAFETY: the caller guarantees a live cursor and unchanged handle.
            unsafe { step_metadata(carrier, writable, action) }
        }
        cursor::VERSIONED_ORDER_VALUE_TAG => {
            // SAFETY: as above.
            unsafe { crate::subtensor::versioned_order::step_order(carrier, writable, action) }
        }
        cursor::CALL_PREIMAGE_VALUE_TAG => {
            // SAFETY: as above.
            unsafe { crate::subtensor::call_preimage::step_preimage(carrier, writable, action) }
        }
        cursor::SHIELD_VALUE_TAG => {
            // SAFETY: as above.
            unsafe { crate::shield::cursor::step_shield(carrier, writable, action) }
        }
        _ => Err(Status::InvalidArgument),
    }
}

/// Dispatches one batch step by the cursor tag at the start of `carrier`.
///
/// # Safety
///
/// As [`step_any`].
unsafe fn step_any_many(
    carrier: NonNull<ValueCursor>,
    writable: &[Extent],
    nodes: MutSlice,
) -> Result<(usize, bool), Status> {
    // SAFETY: the carrier is admitted aligned and readable, and every bit pattern is a tag.
    let tag = unsafe { carrier.cast::<ValueCursorTag>().read() };
    match tag.value() {
        cursor::METADATA_VALUE_TAG
        | cursor::PROOF_TRANSACTION_VALUE_TAG
        | cursor::PROOF_VALUE_VALUE_TAG => {
            // SAFETY: the caller guarantees a live cursor and unchanged handle.
            unsafe { step_metadata_many(carrier, writable, nodes) }
        }
        cursor::VERSIONED_ORDER_VALUE_TAG => {
            // SAFETY: as above.
            unsafe { crate::subtensor::versioned_order::step_order_many(carrier, writable, nodes) }
        }
        cursor::CALL_PREIMAGE_VALUE_TAG => {
            // SAFETY: as above.
            unsafe { crate::subtensor::call_preimage::step_preimage_many(carrier, writable, nodes) }
        }
        cursor::SHIELD_VALUE_TAG => {
            // SAFETY: as above.
            unsafe { crate::shield::cursor::step_shield_many(carrier, writable, nodes) }
        }
        _ => Err(Status::InvalidArgument),
    }
}

/// Admits a metadata-family [`ValueCursor`] and executes `action`.
///
/// # Safety
///
/// `carrier` is aligned for [`ValueCursor`] and readable; `writable` lists every writable buffer.
// reason: stack-frame barrier keeping metadata-family step frames isolated from sibling owners on Cortex-M33.
#[inline(never)]
unsafe fn step_metadata(
    carrier: NonNull<ValueCursor>,
    writable: &[Extent],
    action: StepAction,
) -> Result<bool, Status> {
    // SAFETY: the caller guarantees a cursor an init export wrote.
    let (admitted_walk, _) = unsafe { admit_slices(carrier, writable) }?;
    // SAFETY: the carrier and outputs are admitted and separated; the handle and value stay.
    unsafe { admitted_walk.step(carrier, action) }
}

/// Admits a metadata-family [`ValueCursor`] and advances a batch into `nodes`.
///
/// # Safety
///
/// As [`step_metadata`].
// reason: stack-frame barrier keeping metadata-family batch frames isolated from sibling owners on Cortex-M33.
#[inline(never)]
unsafe fn step_metadata_many(
    carrier: NonNull<ValueCursor>,
    writable: &[Extent],
    nodes: MutSlice,
) -> Result<(usize, bool), Status> {
    // SAFETY: the caller guarantees a cursor an init export wrote.
    let (admitted_walk, separated) = unsafe { admit_slices(carrier, writable) }?;
    // SAFETY: the carrier and the outputs are admitted and separated; the handle and value stay.
    unsafe { admitted_walk.next_many(carrier, nodes, separated) }
}

impl AdmittedWalk {
    /// Advances a batch and publishes the updated cursor on success.
    /// # Safety
    /// As [`Self::step`].
    pub(crate) unsafe fn next_many(
        &self,
        carrier: NonNull<ValueCursor>,
        nodes: MutSlice,
        separated: Separated,
    ) -> Result<(usize, bool), Status> {
        match self {
            // SAFETY: the caller's guarantees pass on unchanged.
            Self::Metadata(walk) => unsafe { walk.next_many(carrier, nodes, separated) },
            // SAFETY: as above.
            Self::Transaction(walk) => unsafe { walk.next_many(carrier, nodes, separated) },
            // SAFETY: as above.
            Self::ProofValue(walk) => unsafe { walk.next_many(carrier, nodes, separated) },
        }
    }

    /// Takes `step` and stores the cursor's progress in `carrier`; a failed step leaves it as it
    /// was.
    ///
    /// # Safety
    ///
    /// `carrier` is the carrier [`admit`] read, writable and separated from every buffer of the
    /// call, and the handle and value stay as the init export left them.
    pub(crate) unsafe fn step(
        &self,
        carrier: NonNull<ValueCursor>,
        step: StepAction,
    ) -> Result<bool, Status> {
        match self {
            // SAFETY: the caller's guarantees pass on unchanged.
            Self::Metadata(walk) => unsafe { walk.step(carrier, step) },
            // SAFETY: as above.
            Self::Transaction(walk) => unsafe { walk.step(carrier, step) },
            // SAFETY: as above.
            Self::ProofValue(walk) => unsafe { walk.step(carrier, step) },
        }
    }
}

impl AdmittedMetadataWalk {
    /// Advances only the staged progress while a metadata batch is being read.
    /// # Safety
    /// As [`AdmittedWalk::step`].
    // reason: stack-frame barrier keeping the metadata batch arm separate from 2 proof arms in
    // next_many on Cortex-M33.
    #[inline(never)]
    unsafe fn next_many(
        &self,
        carrier: NonNull<ValueCursor>,
        nodes: MutSlice,
        separated: Separated,
    ) -> Result<(usize, bool), Status> {
        // SAFETY: the caller guarantees the handle stays as the init export left it.
        let metadata = unsafe { self.bound.view() }?;
        let mut carrier = carrier.cast::<MetadataValueWalk>();
        // SAFETY: the admitted state is aligned, writable and exclusively lent for this call.
        let state = unsafe { carrier.as_mut() };
        // SAFETY: the caller guarantees the value stays readable and unchanged.
        let source = unsafe { admission::input(state.source()) }?;
        // SAFETY: `nodes` is staged and `separated` proves exclusive access.
        let outcome = unsafe {
            next_many_staging(state.progress_mut(), &metadata, source, nodes, separated)
        }?;
        state.clear_tail();
        Ok(outcome)
    }

    /// As [`AdmittedWalk::step`].
    ///
    /// # Safety
    ///
    /// As [`AdmittedWalk::step`].
    // reason: stack-frame barrier keeping the metadata step frame separate from 2 proof arms on
    // Cortex-M33.
    #[inline(never)]
    unsafe fn step(&self, carrier: NonNull<ValueCursor>, step: StepAction) -> Result<bool, Status> {
        // SAFETY: the caller guarantees the handle stays as the init export left it.
        let metadata = unsafe { self.bound.view() }?;
        let mut carrier = carrier.cast::<MetadataValueWalk>();
        // SAFETY: the admitted state is aligned, writable and exclusively lent for this call.
        let state = unsafe { carrier.as_mut() };
        // SAFETY: the caller guarantees the value stays readable and unchanged.
        let source = unsafe { admission::input(state.source()) }?;
        let output = step.take(state.progress_mut(), &metadata, source)?;
        state.clear_tail();
        Ok(output)
    }
}

impl AdmittedTransactionWalk {
    /// Advances only the staged progress while a proof transaction batch is being read.
    ///
    /// # Safety
    ///
    /// As [`AdmittedWalk::step`].
    // reason: separates the proof transaction batch frame from metadata and avoids a second
    // 556-byte Progress stack copy on Cortex-M33 (PR2).
    #[inline(never)]
    unsafe fn next_many(
        &self,
        carrier: NonNull<ValueCursor>,
        nodes: MutSlice,
        separated: Separated,
    ) -> Result<(usize, bool), Status> {
        let mut carrier = carrier.cast::<ProofTransactionValueWalk>();
        // SAFETY: the admitted state is aligned, writable and exclusively lent for this call.
        let state = unsafe { carrier.as_mut() };
        let part = state.part().ok_or(Status::InvalidArgument)?;
        // SAFETY: the caller guarantees the handle stays as the init export left it.
        let source = unsafe { part.bytes(&self.bound) }?;
        if !same(source, state.source()) || state.ownership() != self.bound.ownership().addr() {
            return Err(Status::InvalidArgument);
        }
        // SAFETY: the caller guarantees the proof and workspace stay as init left them.
        let leaf_view = unsafe { self.bound.leaf_view() }?;
        // SAFETY: `nodes` is staged and `separated` proves exclusive access.
        let outcome =
            unsafe { next_many_leaf(state.progress_mut(), &leaf_view, source, nodes, separated) }?;
        state.clear_tail();
        Ok(outcome)
    }

    /// As [`AdmittedWalk::step`], once the part the state names is the one it was started on.
    ///
    /// # Safety
    ///
    /// As [`AdmittedWalk::step`].
    // reason: stack-frame barrier keeping the proof transaction step frame separate from 2
    // sibling arms on Cortex-M33.
    #[inline(never)]
    unsafe fn step(&self, carrier: NonNull<ValueCursor>, step: StepAction) -> Result<bool, Status> {
        let mut carrier = carrier.cast::<ProofTransactionValueWalk>();
        // SAFETY: the admitted state is aligned, writable and exclusively lent for this call.
        let state = unsafe { carrier.as_mut() };
        let part = state.part().ok_or(Status::InvalidArgument)?;
        // SAFETY: the caller guarantees the handle stays as the init export left it.
        let source = unsafe { part.bytes(&self.bound) }?;
        if !same(source, state.source()) || state.ownership() != self.bound.ownership().addr() {
            return Err(Status::InvalidArgument);
        }
        // SAFETY: the caller guarantees the proof and workspace stay as init left them.
        let leaf_view = unsafe { self.bound.leaf_view() }?;
        let output = step.take_leaf(state.progress_mut(), &leaf_view, source)?;
        state.clear_tail();
        Ok(output)
    }
}

impl AdmittedProofValueWalk {
    /// Advances only the staged progress while a proof value batch is being read.
    ///
    /// # Safety
    ///
    /// As [`AdmittedWalk::step`].
    // reason: separates the proof value batch frame from metadata and avoids a second 556-byte
    // Progress stack copy on Cortex-M33 (PR2).
    #[inline(never)]
    unsafe fn next_many(
        &self,
        carrier: NonNull<ValueCursor>,
        nodes: MutSlice,
        separated: Separated,
    ) -> Result<(usize, bool), Status> {
        // SAFETY: the caller guarantees the handle stays as the init export left it.
        let source = unsafe { admission::input(self.bound.encoded()) }?;
        let mut carrier = carrier.cast::<ProofValueWalk>();
        // SAFETY: the admitted state is aligned, writable and exclusively lent for this call.
        let state = unsafe { carrier.as_mut() };
        if !same(source, state.source()) {
            return Err(Status::InvalidArgument);
        }
        // SAFETY: the caller guarantees the envelope and workspace stay as init left them.
        let leaf_view = unsafe { self.bound.leaf_view() }?;
        // SAFETY: `nodes` is staged and `separated` proves exclusive access.
        let outcome =
            unsafe { next_many_leaf(state.progress_mut(), &leaf_view, source, nodes, separated) }?;
        state.clear_tail();
        Ok(outcome)
    }

    /// As [`AdmittedWalk::step`], once the value the state names matches the handle's value.
    ///
    /// # Safety
    ///
    /// As [`AdmittedWalk::step`].
    // reason: stack-frame barrier keeping the proof value step frame separate from 2 sibling arms
    // on Cortex-M33.
    #[inline(never)]
    unsafe fn step(&self, carrier: NonNull<ValueCursor>, step: StepAction) -> Result<bool, Status> {
        // SAFETY: the caller guarantees the handle stays as the init export left it.
        let source = unsafe { admission::input(self.bound.encoded()) }?;
        let mut carrier = carrier.cast::<ProofValueWalk>();
        // SAFETY: the admitted state is aligned, writable and exclusively lent for this call.
        let state = unsafe { carrier.as_mut() };
        if !same(source, state.source()) {
            return Err(Status::InvalidArgument);
        }
        // SAFETY: the caller guarantees the envelope and workspace stay as init left them.
        let leaf_view = unsafe { self.bound.leaf_view() }?;
        let output = step.take_leaf(state.progress_mut(), &leaf_view, source)?;
        state.clear_tail();
        Ok(output)
    }
}

/// Reads the state of an admitted carrier and admits its handle with `writable`.
///
/// # Safety
///
/// The carrier is readable; the handle address its state holds is null or addresses a handle
/// the init export of its kind wrote.
// reason: 1 slice implementation replaces 3 const-generic copies on Cortex-M33.
#[inline(never)]
pub(crate) unsafe fn admit_slices(
    carrier: NonNull<ValueCursor>,
    writable: &[Extent],
) -> Result<(AdmittedWalk, Separated), Status> {
    // SAFETY: the carrier is admitted aligned and readable, and every bit pattern is a tag.
    let tag = unsafe { carrier.cast::<ValueCursorTag>().read() };
    match tag.value() {
        cursor::METADATA_VALUE_TAG => {
            // SAFETY: as above; every field of the state takes every bit pattern, and no
            // other reference to the carrier is live.
            let state = unsafe { carrier.cast::<MetadataValueWalk>().as_ref() };
            let handle = NonNull::new(state.metadata().cast_mut()).map(NonNull::cast);
            let lent = [state.source().extent()];
            // SAFETY: the caller guarantees a handle the init export wrote, when not null.
            let (bound, separated) =
                unsafe { query::admitted_metadata_slices(handle, writable, &lent) }?;
            Ok((AdmittedWalk::Metadata(AdmittedMetadataWalk { bound }), separated))
        }
        cursor::PROOF_TRANSACTION_VALUE_TAG => {
            // SAFETY: as above.
            let state = unsafe { carrier.cast::<ProofTransactionValueWalk>().as_ref() };
            let handle = NonNull::new(state.transaction().cast_mut()).map(NonNull::cast);
            // SAFETY: as above.
            let (bound, separated) =
                unsafe { proof_transaction::admitted_transaction_slices(handle, writable) }?;
            Ok((AdmittedWalk::Transaction(AdmittedTransactionWalk { bound }), separated))
        }
        cursor::PROOF_VALUE_VALUE_TAG => {
            // SAFETY: as above.
            let state = unsafe { carrier.cast::<ProofValueWalk>().as_ref() };
            let handle = NonNull::new(state.value().cast_mut()).map(NonNull::cast);
            // SAFETY: as above.
            let (bound, separated) =
                unsafe { proof_value::admitted_value_slices(handle, writable) }?;
            Ok((AdmittedWalk::ProofValue(AdmittedProofValueWalk { bound }), separated))
        }
        _ => Err(Status::InvalidArgument),
    }
}

/// Whether `bytes` are the caller bytes `stored` describes.
fn same(bytes: &[u8], stored: Slice) -> bool {
    bytes.as_ptr() == stored.ptr && bytes.len() == stored.len
}

/// The status of a failed cursor step.
const fn status(failure: CursorError) -> Status {
    match failure {
        CursorError::InvalidCursor => Status::InvalidArgument,
        CursorError::UnknownType => Status::RuntimeUnknownType,
        CursorError::NestingTooDeep => Status::MetadataNestingTooDeep,
        CursorError::InvalidField | CursorError::Malformed => Status::MetadataMalformed,
    }
}
