//! The value cursor exports over a metadata handle, and the steps of every value cursor.
//!
//! A cursor starts on a value of a type, a call, an event, a pallet error, a runtime API or view
//! function result, a constant or a storage value.

use core::ptr::NonNull;

use metadata::decode::{ItemError, open};
use metadata::registry::TypeId;

use crate::admission;
use crate::metadata::cursor::{MetadataValueWalk, ValueCursor};
use crate::metadata::handle::{self, AdmittedMetadata, Metadata};
use crate::metadata::node::{CursorNode, CursorNodeMutSlice, UninitCursorNode};
use crate::metadata::query::{
    self, MetadataConstant, MetadataRuntimeApiMethod, MetadataStorageEntry, MetadataViewFunction,
    Names, PalletType,
};
use crate::metadata::walk::{self, StepAction};
use crate::range::Extent;
use crate::slice::{self, MutSlice, Slice};
use crate::status::Status;

/// Looks up the type id of a named value cursor item.
type ItemLookup = fn(&open::MetadataView<'_, '_>, &[u8], &[u8]) -> Result<TypeId, Status>;

/// Looks up a runtime API method's result type.
fn lookup_api_result(
    metadata: &open::MetadataView<'_, '_>,
    first: &[u8],
    second: &[u8],
) -> Result<TypeId, Status> {
    metadata
        .api_result_type(first, second)
        .map_err(|failure| item_status(failure, Status::RuntimeUnknownApiMethod))
}

/// Looks up a view function's result type.
fn lookup_view_function_result(
    metadata: &open::MetadataView<'_, '_>,
    first: &[u8],
    second: &[u8],
) -> Result<TypeId, Status> {
    metadata
        .view_function_result_type(first, second)
        .map_err(|failure| item_status(failure, Status::RuntimeUnknownViewFunction))
}

/// Looks up a storage entry's value type.
fn lookup_storage(
    metadata: &open::MetadataView<'_, '_>,
    first: &[u8],
    second: &[u8],
) -> Result<TypeId, Status> {
    metadata
        .storage_value_type(first, second)
        .map_err(|failure| item_status(failure, Status::RuntimeUnknownStorageEntry))
}

/// Where a cursor starts: the type and the encoding of its value.
#[derive(Debug, Clone, Copy)]
struct Start {
    /// The type of the value.
    type_id: TypeId,
    /// The encoding of the value.
    source: Slice,
}

/// The status of a failed item lookup: an unknown item maps to the operation's `unknown` status.
const fn item_status(failure: ItemError, unknown: Status) -> Status {
    match failure {
        ItemError::UnknownStorageEntry
        | ItemError::UnknownApiMethod
        | ItemError::UnknownConstant
        | ItemError::UnknownViewFunction => unknown,
        ItemError::UnknownType => Status::RuntimeUnknownType,
        ItemError::Malformed => Status::MetadataMalformed,
    }
}

/// Starts `out_cursor` on the value `encoded_value` of the type `type_id`.
///
/// # Safety
///
/// `metadata`, when not null, is a handle `bittensor_metal_metadata_init` wrote;
/// `encoded_value` describes readable bytes that stay unchanged while the cursor is used;
/// `out_cursor`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_value_cursor_type_init(
    metadata: Option<NonNull<Metadata>>,
    type_id: u32,
    encoded_value: Slice,
    out_cursor: Option<NonNull<ValueCursor>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { type_init(metadata, type_id, encoded_value, out_cursor) })
}

/// Starts `out_cursor` on the call `encoded`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_value_cursor_type_init`], with `encoded` for the value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_value_cursor_call_init(
    metadata: Option<NonNull<Metadata>>,
    encoded: Slice,
    out_cursor: Option<NonNull<ValueCursor>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { call_init(metadata, encoded, out_cursor) })
}

/// Starts `out_cursor` on the event `encoded` of the pallet `pallet_name`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_value_cursor_type_init`]; `pallet_name` describes readable
/// bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_value_cursor_event_init(
    metadata: Option<NonNull<Metadata>>,
    pallet_name: Slice,
    encoded: Slice,
    out_cursor: Option<NonNull<ValueCursor>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        pallet_init(metadata, pallet_name, encoded, out_cursor, PalletType::Event)
    })
}

/// Starts `out_cursor` on the error `encoded` of the pallet `pallet_name`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_value_cursor_event_init`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_value_cursor_pallet_error_init(
    metadata: Option<NonNull<Metadata>>,
    pallet_name: Slice,
    encoded: Slice,
    out_cursor: Option<NonNull<ValueCursor>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        pallet_init(metadata, pallet_name, encoded, out_cursor, PalletType::Error)
    })
}

/// Starts `out_cursor` on the result `encoded` of the runtime API method `method`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_value_cursor_type_init`]; `method`, when not null, addresses a
/// pair of slices that describe readable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_value_cursor_runtime_api_result_init(
    metadata: Option<NonNull<Metadata>>,
    method: Option<NonNull<MetadataRuntimeApiMethod>>,
    encoded: Slice,
    output_cursor: Option<NonNull<ValueCursor>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        named_init(metadata, method.map(NonNull::cast), encoded, output_cursor, lookup_api_result)
    })
}

/// Starts `output_cursor` on the result `encoded` of the view function `function`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_value_cursor_runtime_api_result_init`], with `function` for
/// `method`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_value_cursor_view_function_result_init(
    metadata: Option<NonNull<Metadata>>,
    function: Option<NonNull<MetadataViewFunction>>,
    encoded: Slice,
    output_cursor: Option<NonNull<ValueCursor>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        named_init(
            metadata,
            function.map(NonNull::cast),
            encoded,
            output_cursor,
            lookup_view_function_result,
        )
    })
}

/// Starts `output_cursor` on the value of the storage entry `entry`, `encoded`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_value_cursor_runtime_api_result_init`], with `entry` for
/// `method`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_value_cursor_storage_init(
    metadata: Option<NonNull<Metadata>>,
    entry: Option<NonNull<MetadataStorageEntry>>,
    encoded: Slice,
    output_cursor: Option<NonNull<ValueCursor>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        named_init(metadata, entry.map(NonNull::cast), encoded, output_cursor, lookup_storage)
    })
}

/// Starts `out_cursor` on the value of the constant `constant`, and lends its encoding in
/// `out_encoded`.
///
/// # Safety
///
/// `metadata`, when not null, is a handle `bittensor_metal_metadata_init` wrote; `constant`,
/// when not null, addresses a pair of slices that describe readable bytes; the out-parameters,
/// when not null, are valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_value_cursor_constant_init(
    metadata: Option<NonNull<Metadata>>,
    constant: Option<NonNull<MetadataConstant>>,
    out_cursor: Option<NonNull<ValueCursor>>,
    out_encoded: Option<NonNull<Slice>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { constant_init(metadata, constant, out_cursor, out_encoded) })
}

const _: () =
    assert!(align_of::<ValueCursor>() == size_of::<u64>(), "ValueCursor is 8-byte aligned");

/// Writes the next node of `cursor` to `out_node`, and whether there was one to
/// `out_has_value`.
///
/// # Safety
///
/// `cursor`, when not null and aligned, is a cursor an init export wrote, whose handle and value
/// are unchanged; the out-parameters, when not null, are valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_value_cursor_next(
    cursor: Option<NonNull<ValueCursor>>,
    out_node: Option<NonNull<CursorNode>>,
    out_has_value: Option<NonNull<u8>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        walk::cursor_next(
            cursor.map(NonNull::cast),
            size_of::<ValueCursor>(),
            out_node,
            out_has_value,
            step_metadata,
        )
    })
}

/// Writes up to `scratch_nodes.len` next nodes of `cursor` to `scratch_nodes`, how many to
/// `out_written`, and whether the value is complete to `out_done`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_value_cursor_next`]; `scratch_nodes`, when not empty,
/// describes writable nodes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_value_cursor_next_many(
    cursor: Option<NonNull<ValueCursor>>,
    scratch_nodes: CursorNodeMutSlice,
    out_written: Option<NonNull<usize>>,
    out_done: Option<NonNull<u8>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        walk::cursor_next_many(
            cursor.map(NonNull::cast),
            size_of::<ValueCursor>(),
            scratch_nodes,
            out_written,
            out_done,
            step_metadata_many,
        )
    })
}

/// Skips the children of the last node of `cursor`, and writes whether it had any to
/// `out_skipped`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_value_cursor_next`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_value_cursor_skip(
    cursor: Option<NonNull<ValueCursor>>,
    out_skipped: Option<NonNull<u8>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        walk::cursor_skip(
            cursor.map(NonNull::cast),
            size_of::<ValueCursor>(),
            out_skipped,
            step_metadata,
        )
    })
}

/// Starts a cursor on a value of a type.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_value_cursor_type_init`].
unsafe fn type_init(
    carrier: Option<NonNull<Metadata>>,
    type_id: u32,
    encoded: Slice,
    output: Option<NonNull<ValueCursor>>,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees a handle the init export wrote.
    let bound = unsafe { handle::admit_metadata(carrier) }?;
    let target = Extent::pointee(output).range().map_err(Status::extent)?;
    let [own, bytes, tables] = bound.retained();
    for borrowed in [own, bytes, tables, encoded.extent()] {
        if let Some(input) = borrowed.range().map_err(Status::extent)?
            && let Some(destination) = target
            && destination.overlaps(input)
        {
            return Err(Status::OverlappingRanges);
        }
    }
    if isize::try_from(encoded.len).is_err() {
        return Err(Status::InvalidArgument);
    }
    let value = if encoded.len == 0 { Slice::lent(&[]) } else { encoded };
    let Ok(type_count) = u32::try_from(bound.opened().counts.type_count) else {
        return Err(Status::InvalidArgument);
    };
    if type_id >= type_count {
        return Err(Status::RuntimeUnknownType);
    }
    let output = output.ok_or(Status::InvalidArgument)?;
    if !output.is_aligned() {
        return Err(Status::MisalignedBuffer);
    }
    // SAFETY: admission checked the carrier's extent and separated it. It is aligned here.
    unsafe { write_cursor(bound.address(), output, TypeId::new(type_id), value) };
    Ok(())
}

/// Starts a cursor on a call.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_value_cursor_call_init`].
unsafe fn call_init(
    carrier: Option<NonNull<Metadata>>,
    encoded: Slice,
    output: Option<NonNull<ValueCursor>>,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees a handle the init export wrote.
    let bound = unsafe { handle::admit_metadata(carrier) }?;
    let target = Extent::pointee(output).range().map_err(Status::extent)?;
    let [own, bytes, tables] = bound.retained();
    for borrowed in [own, bytes, tables, encoded.extent()] {
        if let Some(input) = borrowed.range().map_err(Status::extent)?
            && let Some(destination) = target
            && destination.overlaps(input)
        {
            return Err(Status::OverlappingRanges);
        }
    }
    if isize::try_from(encoded.len).is_err() {
        return Err(Status::InvalidArgument);
    }
    let value = if encoded.len == 0 { Slice::lent(&[]) } else { encoded };
    let output = output.ok_or(Status::InvalidArgument)?;
    if !output.is_aligned() {
        return Err(Status::MisalignedBuffer);
    }
    // SAFETY: admission checked the carrier's extent and separated it. It is aligned here.
    unsafe { write_cursor(bound.address(), output, bound.opened().call_ty, value) };
    Ok(())
}

/// Starts a cursor on an event or a pallet error.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_value_cursor_event_init`].
unsafe fn pallet_init(
    carrier: Option<NonNull<Metadata>>,
    pallet_name: Slice,
    encoded: Slice,
    output: Option<NonNull<ValueCursor>>,
    lookup: PalletType,
) -> Result<(), Status> {
    let writable = [Extent::pointee(output)];
    let lent = [pallet_name.extent(), encoded.extent()];
    // SAFETY: the caller guarantees a handle the init export wrote.
    let (bound, _) = unsafe { query::admitted_metadata(carrier, writable, lent) }?;
    // SAFETY: the caller guarantees the name is readable.
    let name = unsafe { admission::input(pallet_name) }?;
    // SAFETY: the caller guarantees the value is readable.
    let value = unsafe { admission::input(encoded) }?;
    // SAFETY: the handle is admitted and its bytes stay as init left them.
    let metadata = unsafe { bound.view() }?;
    let source = Slice { ptr: value.as_ptr(), len: value.len() };
    let start = Start { type_id: lookup.lookup(&metadata, name)?, source };
    // SAFETY: the carrier is separated from every buffer of the call.
    unsafe { publish(&bound, output, &start) }
}

/// The admitted metadata, lookup names and encoded slice for a named value cursor init.
struct AdmittedNamedCursor<'call> {
    /// The admitted metadata handle.
    bound: AdmittedMetadata,
    /// The first lookup name (pallet or API).
    first: &'call [u8],
    /// The second lookup name (entry, method or view function).
    second: &'call [u8],
    /// The encoded value slice.
    source: Slice,
}

/// Admits a named value cursor init's metadata handle, name pair and encoded value out of line so
/// its admission arrays stay off `named_init`'s frame during metadata lookups.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_value_cursor_runtime_api_result_init`].
// reason: stack-frame barrier keeping admission arrays and `NamePair` off `named_init` during
// metadata lookups on Cortex-M33.
#[inline(never)]
unsafe fn admit_named_init<'call>(
    carrier: Option<NonNull<Metadata>>,
    pair: Option<NonNull<Names>>,
    encoded: Slice,
    output: Option<NonNull<ValueCursor>>,
) -> Result<AdmittedNamedCursor<'call>, Status> {
    // SAFETY: the caller guarantees a readable pair.
    let pair = unsafe { query::name_pair(pair) }?;
    let [extent, first_name, second_name] = pair.extents();
    let lent = [extent, first_name, second_name, encoded.extent()];
    // SAFETY: the caller guarantees a handle the init export wrote.
    let (bound, _) = unsafe { query::admitted_metadata(carrier, [Extent::pointee(output)], lent) }?;
    // SAFETY: the caller guarantees the names are readable.
    let (first, second) = unsafe { pair.names() }?;
    // SAFETY: the caller guarantees the value is readable.
    let value = unsafe { admission::input(encoded) }?;
    let source = Slice { ptr: value.as_ptr(), len: value.len() };
    Ok(AdmittedNamedCursor { bound, first, second, source })
}

/// Starts a cursor on a value selected by a name pair (runtime API result, view function result,
/// or storage value).
///
/// # Safety
///
/// As [`bittensor_metal_metadata_value_cursor_runtime_api_result_init`].
unsafe fn named_init(
    carrier: Option<NonNull<Metadata>>,
    pair: Option<NonNull<Names>>,
    encoded: Slice,
    output: Option<NonNull<ValueCursor>>,
    lookup: ItemLookup,
) -> Result<(), Status> {
    // SAFETY: the caller's guarantees pass on unchanged.
    let admitted_named = unsafe { admit_named_init(carrier, pair, encoded, output) }?;
    // SAFETY: the handle is admitted and its bytes stay as init left them.
    let metadata = unsafe { admitted_named.bound.view() }?;
    let type_id = lookup(&metadata, admitted_named.first, admitted_named.second)?;
    let output = slice::aligned(output).map_err(Status::pointer)?;
    // SAFETY: the carrier is admitted aligned and separated from every buffer of the call.
    unsafe { write_cursor(admitted_named.bound.address(), output, type_id, admitted_named.source) };
    Ok(())
}

/// Starts a cursor on a constant and lends its encoding.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_value_cursor_constant_init`].
unsafe fn constant_init(
    carrier: Option<NonNull<Metadata>>,
    constant: Option<NonNull<MetadataConstant>>,
    output: Option<NonNull<ValueCursor>>,
    out_encoded: Option<NonNull<Slice>>,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees a readable pair.
    let pair = unsafe { query::name_pair(constant.map(NonNull::cast)) }?;
    let writable = [Extent::pointee(output), Extent::pointee(out_encoded)];
    // SAFETY: the caller guarantees a handle the init export wrote.
    let (bound, _) = unsafe { query::admitted_metadata(carrier, writable, pair.extents()) }?;
    // SAFETY: the caller guarantees the names are readable.
    let (pallet_name, constant_name) = unsafe { pair.names() }?;
    // SAFETY: the handle is admitted and its bytes stay as init left them.
    let metadata = unsafe { bound.view() }?;
    let found = metadata
        .constant_value(pallet_name, constant_name)
        .map_err(|failure| item_status(failure, Status::RuntimeUnknownConstant))?;
    let out_encoded = slice::aligned(out_encoded).map_err(Status::pointer)?;
    let encoded = found.encoded;
    let source = Slice { ptr: encoded.as_ptr(), len: encoded.len() };
    let start = Start { type_id: found.type_id, source };
    // SAFETY: the carrier is separated from every buffer of the call.
    unsafe { publish(&bound, output, &start) }?;
    // SAFETY: the out-parameter is admitted and separated from every buffer.
    unsafe { admission::put(out_encoded, Slice { ptr: encoded.as_ptr(), len: encoded.len() }) };
    Ok(())
}

/// Writes a cursor at `start` to `out`.
///
/// # Safety
///
/// `out`, when not null and aligned, is valid for a write of a cursor and separated from every
/// buffer of the call.
unsafe fn publish(
    bound: &AdmittedMetadata,
    output: Option<NonNull<ValueCursor>>,
    start: &Start,
) -> Result<(), Status> {
    let output = slice::aligned(output).map_err(Status::pointer)?;
    // SAFETY: the caller guarantees writable and separated storage; `aligned` checked it.
    unsafe { write_cursor(bound.address(), output, start.type_id, start.source) };
    Ok(())
}

/// Writes a value cursor in the admitted destination.
/// # Safety
/// `out` is aligned and valid for a write of a cursor, and its extent is separated from the
/// other buffers of the call.
unsafe fn write_cursor(
    metadata: *const u8,
    output: NonNull<ValueCursor>,
    type_id: TypeId,
    source: Slice,
) {
    // SAFETY: the aligned and writable destination holds the state.
    unsafe { MetadataValueWalk::write_start(output, metadata, source, type_id) };
}

/// Admits a [`ValueCursor`] and executes `action`.
///
/// # Safety
///
/// `carrier` is aligned for [`ValueCursor`] and readable; `writable` lists every writable buffer.
unsafe fn step_metadata(
    carrier: NonNull<u8>,
    writable: &[Extent],
    action: StepAction,
) -> Result<bool, Status> {
    let carrier = carrier.cast::<ValueCursor>();
    // SAFETY: the caller guarantees a cursor an init export wrote.
    let (admitted_walk, _) = unsafe { walk::admit_slices(carrier, writable) }?;
    // SAFETY: the carrier and outputs are admitted and separated; the handle and value stay.
    unsafe { admitted_walk.step(carrier, action) }
}

/// Admits a [`ValueCursor`] and advances a batch into `nodes`.
///
/// # Safety
///
/// `carrier` is aligned for [`ValueCursor`] and readable; `writable` lists every writable buffer.
unsafe fn step_metadata_many(
    carrier: NonNull<u8>,
    writable: &[Extent],
    nodes: MutSlice,
) -> Result<(usize, bool), Status> {
    let carrier = carrier.cast::<ValueCursor>();
    // SAFETY: the caller guarantees a cursor an init export wrote.
    let (admitted_walk, separated) = unsafe { walk::admit_slices(carrier, writable) }?;
    // SAFETY: `staging` validated alignment and extent; `separated` proves exclusive access.
    let slots = unsafe { UninitCursorNode::slice_from_staging(nodes, separated) }?;
    // SAFETY: the carrier and the outputs are admitted and separated; the handle and value stay.
    unsafe { admitted_walk.next_many(carrier, slots) }
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::vec::Vec;
    use core::ptr;

    use vectors::table::Row;
    use vectors::{bit_sequence, regression};

    use super::*;
    use crate::metadata::cursor::{self, ValueEncoderCursor};
    use crate::metadata::encoder::{self, BitSequenceInput};
    use crate::metadata::tests::{self, Carrier, Draws, Opened, Proven};
    use crate::metadata::{node, proof_value};
    use crate::runtime;

    /// Offset of the handle address in a metadata value cursor, after the two words of the tag.
    const WALK_OWNER: usize = 2 * size_of::<u32>();

    /// Offset of the progress in a metadata value cursor, after the handle and the value.
    const WALK_PROGRESS: usize = WALK_OWNER + 3 * size_of::<usize>();

    /// Offset of the bytes visited in a progress.
    const POSITION: usize = WALK_PROGRESS;

    /// Offset of the first frame in a progress, after the position and the root type.
    const FRAMES: usize = WALK_PROGRESS + 2 * size_of::<u32>();

    /// Bytes of a frame: its next child and the children still to visit.
    const FRAME_BYTES: usize = 2 * size_of::<u32>();

    /// Offset of the children still to visit in the first frame.
    const FIRST_REMAINING: usize = FRAMES + size_of::<u32>();

    /// Offset of the second frame.
    const SECOND_FRAME: usize = FRAMES + FRAME_BYTES;

    /// Frames of a progress: one per level up to the nesting limit.
    const FRAME_COUNT: usize = 65;

    /// Byte written into inactive cursor frames to detect unintended reads.
    const POISON_FRAME_BYTE: u8 = 0xA7;

    /// Forged cursor position past the end of an 8-byte value.
    const PAST_THE_VALUE: u32 = 9;

    /// Forged child count larger than an account's elements.
    const FORGED_REMAINING: u32 = 19;

    /// Type id of `Compact<()>` in the pinned metadata.
    const COMPACT_UNIT_TYPE: u32 = 165;

    /// Recorded Subtensor spec-432 metadata for regression decode tests.
    static SPEC_432: &[u8] = include_bytes!("../../../../tests/vectors/subtensor_spec_432.scale");

    /// Offset of the packed frame kinds in a progress.
    const KINDS: usize = FRAMES + FRAME_COUNT * FRAME_BYTES;

    /// Bytes of the packed frame kinds: three bits for each frame.
    const KIND_BYTES: usize = 25;

    /// Offset of the number of open frames.
    const OPEN_FRAMES: usize = KINDS + KIND_BYTES;

    /// Offset of the started flag.
    const STARTED: usize = OPEN_FRAMES + 1;

    /// Offset of the skip flag.
    const CAN_SKIP: usize = STARTED + 1;

    /// Bytes of a progress.
    const PROGRESS_BYTES: usize = CAN_SKIP + 1 - WALK_PROGRESS;

    /// A count a failed step leaves in place.
    const UNTOUCHED_WORD: usize = 0xA5A5;

    /// The encoding of 42 as a `u64`.
    const FORTY_TWO: [u8; 8] = [42, 0, 0, 0, 0, 0, 0, 0];

    /// Bytes of a zero `System.Account` value.
    const ACCOUNT_BYTES: usize = 56;

    /// Nodes of a `System.Account` value.
    const ACCOUNT_NODES: usize = 14;

    /// Nodes a batch of a test holds.
    const BATCH: usize = 7;

    /// The deepest value under the nesting limit.
    const DEEPEST: u8 = 64;

    /// Rounds of a test of drawn bytes.
    const ROUNDS: u32 = 64;

    /// What a batch step wrote: the nodes and whether the value is complete.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    struct Batch {
        /// Nodes written.
        written: usize,
        /// `BITTENSOR_METAL_TRUE` once the value is complete.
        done: u8,
    }

    /// The end of a walk to the end of a value.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Walked {
        /// The walk visited `count` nodes, the deepest at `deepest`.
        Finished {
            /// The depth of the deepest node.
            deepest: u8,
            /// Nodes visited.
            count: usize,
        },
        /// A step failed with this status and left every output.
        Failed(Status),
    }

    /// A nesting of `Sudo.sudo` calls around a `System.remark`, and the depth it reaches.
    #[derive(Debug, Clone, Copy)]
    struct Nesting {
        /// `Sudo.sudo` calls around the remark.
        sudo: usize,
        /// The remark's argument.
        remark: &'static [u8],
        /// The depth of the deepest node.
        depth: u8,
    }

    /// The type of `Balances.TotalIssuance`.
    fn total_issuance(opened: &Opened) -> u32 {
        opened.metadata().storage_value_type(b"Balances", b"TotalIssuance").unwrap().get()
    }

    /// The type of `System.Account`.
    fn account(opened: &Opened) -> u32 {
        opened.metadata().storage_value_type(b"System", b"Account").unwrap().get()
    }

    /// The offset of node `index` in node scratch.
    fn node_offset(index: usize) -> usize {
        index.checked_mul(size_of::<CursorNode>()).unwrap()
    }

    /// Starts `cursor` on `encoded` of `type_id`.
    fn type_init(opened: &Opened, type_id: u32, encoded: Slice, cursor: &mut Carrier) -> Status {
        // SAFETY: every buffer outlives the call; the handle is one init wrote.
        unsafe {
            bittensor_metal_metadata_value_cursor_type_init(
                opened.handle(),
                type_id,
                encoded,
                cursor.as_ptr(),
            )
        }
    }

    #[test]
    fn overflowing_type_cursor_is_rejected_before_the_unknown_type() {
        let opened = Opened::pinned();
        let output = NonNull::new(ptr::without_provenance_mut(usize::MAX - 7));
        // SAFETY: the overflow precludes any output access; the handle and input are valid.
        let status = unsafe {
            bittensor_metal_metadata_value_cursor_type_init(
                opened.handle(),
                u32::MAX,
                tests::lent(&[]),
                output,
            )
        };
        assert_eq!(status, Status::InvalidArgument);
    }

    /// Starts `cursor` on the storage value of `pallet` and `entry`.
    fn storage_init(
        opened: &Opened,
        pallet: &[u8],
        entry: &[u8],
        value: &[u8],
        cursor: &mut Carrier,
    ) -> Status {
        let pair = MetadataStorageEntry {
            pallet_name: tests::lent(pallet),
            entry_name: tests::lent(entry),
        };
        // SAFETY: as for `type_init`.
        unsafe {
            bittensor_metal_metadata_value_cursor_storage_init(
                opened.handle(),
                Some(NonNull::from(&pair)),
                tests::lent(value),
                cursor.as_ptr(),
            )
        }
    }

    /// Starts `cursor` on the result of the runtime API method `api` and `method`.
    fn api_init(
        opened: &Opened,
        api: &[u8],
        method: &[u8],
        value: &[u8],
        cursor: &mut Carrier,
    ) -> Status {
        let pair = MetadataRuntimeApiMethod {
            api_name: tests::lent(api),
            method_name: tests::lent(method),
        };
        // SAFETY: as for `type_init`.
        unsafe {
            bittensor_metal_metadata_value_cursor_runtime_api_result_init(
                opened.handle(),
                Some(NonNull::from(&pair)),
                tests::lent(value),
                cursor.as_ptr(),
            )
        }
    }

    /// Starts `cursor` on the result of the view function `function` of the proxy pallet.
    fn view_init(opened: &Opened, function: &[u8], value: &[u8], cursor: &mut Carrier) -> Status {
        let pair = MetadataViewFunction {
            pallet_name: tests::lent(b"Proxy"),
            function_name: tests::lent(function),
        };
        // SAFETY: as for `type_init`.
        unsafe {
            bittensor_metal_metadata_value_cursor_view_function_result_init(
                opened.handle(),
                Some(NonNull::from(&pair)),
                tests::lent(value),
                cursor.as_ptr(),
            )
        }
    }

    /// Starts `cursor` on the constant `constant` of the system pallet and lends its encoding.
    fn constant_init(
        opened: &Opened,
        constant: &[u8],
        cursor: &mut Carrier,
        output: &mut Slice,
    ) -> Status {
        let pair = MetadataConstant {
            pallet_name: tests::lent(b"System"),
            constant_name: tests::lent(constant),
        };
        // SAFETY: as for `type_init`.
        unsafe {
            bittensor_metal_metadata_value_cursor_constant_init(
                opened.handle(),
                Some(NonNull::from(&pair)),
                cursor.as_ptr(),
                Some(NonNull::from(output)),
            )
        }
    }

    /// Steps `cursor` into `node` and `has_value`.
    fn next(cursor: &mut Carrier, node: &mut Carrier, has_value: &mut u8) -> Status {
        // SAFETY: every buffer outlives the call; the cursor is tested as given.
        unsafe {
            bittensor_metal_metadata_value_cursor_next(
                cursor.as_ptr(),
                node.as_ptr(),
                Some(NonNull::from(has_value)),
            )
        }
    }

    /// Skips the children of the last node of `cursor`.
    fn skip(cursor: &mut Carrier, skipped: &mut u8) -> Status {
        // SAFETY: as for `next`.
        unsafe {
            bittensor_metal_metadata_value_cursor_skip(
                cursor.as_ptr(),
                Some(NonNull::from(skipped)),
            )
        }
    }

    /// Steps `cursor` over `len` nodes of `nodes` from node `first`.
    fn next_many(
        cursor: &mut Carrier,
        nodes: &mut Carrier,
        first: usize,
        len: usize,
        batch: &mut Batch,
    ) -> Status {
        let start = nodes.at::<CursorNode>(node_offset(first)).unwrap();
        let scratch = CursorNodeMutSlice { ptr: start.as_ptr(), len };
        // SAFETY: as for `next`.
        unsafe {
            bittensor_metal_metadata_value_cursor_next_many(
                cursor.as_ptr(),
                scratch,
                Some(NonNull::from(&mut batch.written)),
                Some(NonNull::from(&mut batch.done)),
            )
        }
    }

    /// The node at `offset` in `nodes`.
    fn node_at(nodes: &mut Carrier, offset: usize) -> CursorNode {
        let node = nodes.at::<CursorNode>(offset).unwrap();
        // SAFETY: the carrier is aligned and holds a node there; every bit pattern is a node.
        unsafe { node.read() }
    }

    /// The bytes `slice` describes, which a test lent or the pinned metadata holds.
    fn bytes_of(slice: Slice) -> &'static [u8] {
        // SAFETY: every published slice of a test borrows a buffer that outlives the test.
        unsafe { admission::input(slice) }.unwrap()
    }

    /// Asserts that `next` and `skip` reject `forged` and leave every output.
    fn expect_invalid(forged: &Carrier) {
        let mut cursor = forged.clone();
        let mut node = Carrier::of::<CursorNode>(tests::MARKER);
        let mut has_value = tests::MARKER;
        assert_eq!(next(&mut cursor, &mut node, &mut has_value), Status::InvalidArgument);
        assert_eq!(&cursor, forged);
        assert_eq!(node, Carrier::of::<CursorNode>(tests::MARKER));
        assert_eq!(has_value, tests::MARKER);
        let mut skipped = tests::MARKER;
        assert_eq!(skip(&mut cursor, &mut skipped), Status::InvalidArgument);
        assert_eq!(&cursor, forged);
        assert_eq!(skipped, tests::MARKER);
    }

    /// `forged` with the byte at `offset` set to `byte`.
    fn with_byte(forged: &Carrier, offset: usize, byte: u8) -> Carrier {
        let mut copy = forged.clone();
        copy.put(offset, byte);
        copy
    }

    /// Steps a copy of `initial` to its end, node by node.
    fn walk_nodes(initial: &Carrier) -> Walked {
        let mut cursor = initial.clone();
        let mut deepest = 0;
        let mut count = 0_usize;
        loop {
            let before = cursor.clone();
            let mut node = Carrier::of::<CursorNode>(tests::MARKER);
            let mut has_value = tests::MARKER;
            let status = next(&mut cursor, &mut node, &mut has_value);
            if status != Status::Ok {
                assert_eq!((&cursor, has_value), (&before, tests::MARKER));
                assert_eq!(node, Carrier::of::<CursorNode>(tests::MARKER));
                return Walked::Failed(status);
            }
            if has_value == runtime::FALSE {
                return Walked::Finished { deepest, count };
            }
            deepest = deepest.max(node_at(&mut node, 0).depth);
            count = count.checked_add(1).unwrap();
        }
    }

    /// Steps a copy of `initial` to its end, a batch at a time.
    fn walk_batches(initial: &Carrier) -> Walked {
        let mut cursor = initial.clone();
        let mut deepest = 0;
        let mut count = 0_usize;
        loop {
            let before = cursor.clone();
            let mut nodes = Carrier::filled(node_offset(BATCH), tests::MARKER);
            let mut batch = Batch { written: UNTOUCHED_WORD, done: tests::MARKER };
            let status = next_many(&mut cursor, &mut nodes, 0, BATCH, &mut batch);
            if status != Status::Ok {
                assert_eq!(cursor, before);
                assert_eq!(batch, Batch { written: UNTOUCHED_WORD, done: tests::MARKER });
                return Walked::Failed(status);
            }
            for index in 0..batch.written {
                deepest = deepest.max(node_at(&mut nodes, node_offset(index)).depth);
            }
            count = count.checked_add(batch.written).unwrap();
            if batch.done == runtime::TRUE {
                return Walked::Finished { deepest, count };
            }
        }
    }

    /// Steps `cursor` to its end and asserts that the encodings of its nodes are `expected`.
    fn drain(cursor: &mut Carrier, expected: &[u8]) {
        let mut reconstructed = 0;
        let mut count = 0_usize;
        loop {
            let mut node = Carrier::of::<CursorNode>(0);
            let mut has_value = tests::MARKER;
            assert_eq!(next(cursor, &mut node, &mut has_value), Status::Ok);
            if has_value == runtime::FALSE {
                break;
            }
            let bytes = bytes_of(node_at(&mut node, 0).encoded);
            assert!(expected.get(reconstructed..).is_some_and(|rest| rest.starts_with(bytes)));
            reconstructed = reconstructed.checked_add(bytes.len()).unwrap();
            count = count.checked_add(1).unwrap();
        }
        assert_ne!(count, 0);
        assert_eq!(reconstructed, expected.len());
    }

    /// The text of the cell `field` of `row`.
    fn text(row: &Row, field: &str) -> &'static [u8] {
        row.get(field).unwrap().as_str().as_bytes()
    }

    /// The bytes of the hex cell `field` of `row`.
    fn hex(row: &Row, field: &str) -> Vec<u8> {
        let cell = row.get(field).unwrap();
        let mut bytes = alloc::vec![0_u8; cell.byte_len()];
        cell.parse_bytes_into(&mut bytes).unwrap();
        bytes
    }

    /// The call of `nesting.sudo` `Sudo.sudo` calls around a `System.remark` of `nesting.remark`.
    fn nested_call(opened: &Opened, nesting: &Nesting) -> Vec<u8> {
        let metadata = opened.metadata();
        let sudo = metadata.call_encoding(b"Sudo", b"sudo").unwrap().unwrap();
        let remark = metadata.call_encoding(b"System", b"remark").unwrap().unwrap();
        let mut call = Vec::new();
        for _ in 0..nesting.sudo {
            call.extend_from_slice(&[sudo.pallet_index, sudo.call_index]);
        }
        call.extend_from_slice(&[remark.pallet_index, remark.call_index]);
        call.extend_from_slice(nesting.remark);
        call
    }

    /// Asserts that a cursor at the start of a value `depth` levels deep reaches it, or fails at
    /// the nesting limit, in single steps, in batches and in a skip.
    fn check_depth(initial: &Carrier, depth: u8) {
        let expected = if depth > DEEPEST {
            Walked::Failed(Status::MetadataNestingTooDeep)
        } else {
            Walked::Finished { deepest: depth, count: usize::from(depth).checked_add(1).unwrap() }
        };
        assert_eq!(walk_nodes(initial), expected);
        assert_eq!(walk_batches(initial), expected);
        let mut cursor = initial.clone();
        let mut node = Carrier::of::<CursorNode>(tests::MARKER);
        let mut has_value = tests::MARKER;
        assert_eq!(next(&mut cursor, &mut node, &mut has_value), Status::Ok);
        let before_skip = cursor.clone();
        let mut skipped = tests::MARKER;
        let skip_status = skip(&mut cursor, &mut skipped);
        if depth > DEEPEST {
            assert_eq!((skip_status, skipped), (Status::MetadataNestingTooDeep, tests::MARKER));
            assert_eq!(cursor, before_skip);
            return;
        }
        assert_eq!((skip_status, skipped), (Status::Ok, runtime::TRUE));
        assert_eq!(next(&mut cursor, &mut node, &mut has_value), Status::Ok);
        assert_eq!(has_value, runtime::FALSE);
    }

    /// Asserts that `leaf` is the `u64` 42 that `encoded` holds, one level deep.
    fn check_forty_two(leaf: &CursorNode, encoded: &[u8]) {
        assert_eq!((leaf.value.kind, leaf.depth), (node::KIND_PRIMITIVE, 1));
        // SAFETY: the kind is a primitive, whose detail is the primitive's kind.
        assert_eq!(unsafe { leaf.value.detail.primitive }, node::PRIMITIVE_U64);
        // SAFETY: the kind is a primitive, whose payload is the primitive.
        let primitive = unsafe { leaf.value.payload.primitive_value };
        // SAFETY: the primitive's kind is a `u64`.
        assert_eq!(unsafe { primitive.u64 }, 42);
        assert_eq!(bytes_of(leaf.type_name), b"u64");
        assert_eq!((leaf.field_name.ptr, leaf.field_name.len), (ptr::null(), 0));
        assert_eq!((leaf.encoded.ptr, leaf.encoded.len), (encoded.as_ptr(), encoded.len()));
    }

    /// Draws a byte into each of `bytes`.
    fn draw_into<'carrier>(draws: &mut Draws, bytes: impl Iterator<Item = &'carrier mut u8>) {
        for byte in bytes {
            *byte = draws.byte();
        }
    }

    #[test]
    fn a_zeroed_value_cursor_is_rejected() {
        expect_invalid(&Carrier::of::<ValueCursor>(0));
        let mut zeroed = Carrier::of::<ValueCursor>(0);
        let mut nodes = Carrier::filled(size_of::<CursorNode>(), tests::MARKER);
        let mut batch = Batch { written: UNTOUCHED_WORD, done: tests::MARKER };
        let status = next_many(&mut zeroed, &mut nodes, 0, 1, &mut batch);
        assert_eq!(status, Status::InvalidArgument);
        assert_eq!(batch, Batch { written: UNTOUCHED_WORD, done: tests::MARKER });
    }

    #[test]
    fn random_value_cursor_bytes_reach_a_boundary_error() {
        let opened = Opened::pinned();
        let mut draws = Draws::new(0x5641_4C43);
        for _ in 0..ROUNDS {
            let mut forged = Carrier::of::<ValueCursor>(0);
            draw_into(&mut draws, forged.bytes_mut().iter_mut());
            expect_invalid(&forged);
            forged.put::<u32>(0, cursor::METADATA_VALUE_TAG);
            for owner in [0, opened.address().wrapping_add(1)] {
                forged.put::<usize>(WALK_OWNER, owner);
                expect_invalid(&forged);
            }
        }
    }

    #[test]
    fn random_progress_over_a_real_handle_reaches_a_status() {
        let opened = Opened::pinned();
        let encoded = [0_u8; ACCOUNT_BYTES];
        let mut initial = Carrier::of::<ValueCursor>(tests::MARKER);
        assert_eq!(
            type_init(opened, account(opened), tests::lent(&encoded), &mut initial),
            Status::Ok
        );
        let mut draws = Draws::new(0x5056_4354);
        for _ in 0..ROUNDS {
            let mut forged = initial.clone();
            let progress = forged.bytes_mut().iter_mut().skip(WALK_PROGRESS).take(PROGRESS_BYTES);
            draw_into(&mut draws, progress);
            let mut node = Carrier::of::<CursorNode>(tests::MARKER);
            let mut has_value = tests::MARKER;
            let before = forged.clone();
            if next(&mut forged, &mut node, &mut has_value) != Status::Ok {
                assert_eq!((&forged, has_value), (&before, tests::MARKER));
            }
            let mut skipped = tests::MARKER;
            let _: Status = skip(&mut forged, &mut skipped);
        }
    }

    #[test]
    fn value_cursor_traverses_an_exact_nominal_value() {
        let opened = Opened::pinned();
        let type_id = total_issuance(opened);
        let storage = [[0; 8], FORTY_TWO];
        let encoded = storage[1].as_slice();
        let mut cursor = Carrier::of::<ValueCursor>(tests::MARKER);
        let unknown = opened.metadata().type_count();
        assert_eq!(
            type_init(opened, unknown, tests::lent(encoded), &mut cursor),
            Status::RuntimeUnknownType
        );
        assert_eq!(cursor, Carrier::of::<ValueCursor>(tests::MARKER));
        assert_eq!(type_init(opened, type_id, tests::lent(encoded), &mut cursor), Status::Ok);
        let mut node = Carrier::of::<CursorNode>(tests::MARKER);
        let mut has_value = 0;
        assert_eq!(next(&mut cursor, &mut node, &mut has_value), Status::Ok);
        let root = node_at(&mut node, 0);
        assert_eq!(
            (has_value, root.value.kind, root.type_id),
            (runtime::TRUE, node::KIND_COMPOSITE, type_id)
        );
        assert_eq!((root.value.child_count, root.depth, root.encoded.len), (1, 0, 0));
        assert_eq!((root.type_name.ptr, root.type_name.len), (ptr::null(), 0));
        has_value = tests::MARKER;
        assert_eq!(next(&mut cursor, &mut node, &mut has_value), Status::Ok);
        assert_eq!(has_value, runtime::TRUE);
        check_forty_two(&node_at(&mut node, 0), encoded);
        has_value = tests::MARKER;
        assert_eq!(next(&mut cursor, &mut node, &mut has_value), Status::Ok);
        assert_eq!((has_value, node), (runtime::FALSE, Carrier::of::<CursorNode>(0)));
    }

    #[test]
    fn nested_sudo_calls_preserve_the_63_64_65_depth_boundary() {
        let opened = Opened::pinned();
        let nestings = [
            Nesting { sudo: 30, remark: &[4, 7], depth: 63 },
            Nesting { sudo: 31, remark: &[0], depth: 64 },
            Nesting { sudo: 31, remark: &[4, 7], depth: 65 },
        ];
        for nesting in nestings {
            let call = nested_call(opened, &nesting);
            let mut cursor = Carrier::of::<ValueCursor>(tests::MARKER);
            // SAFETY: every buffer outlives the call; the handle is one init wrote.
            let status = unsafe {
                bittensor_metal_metadata_value_cursor_call_init(
                    opened.handle(),
                    tests::lent(&call),
                    cursor.as_ptr(),
                )
            };
            assert_eq!(status, Status::Ok);
            check_depth(&cursor, nesting.depth);
        }
    }

    #[test]
    fn nested_sudo_calls_preserve_the_63_64_65_depth_boundary_through_a_proof_value() {
        let opened = Opened::pinned();
        let nestings = [
            Nesting { sudo: 30, remark: &[4, 7], depth: 63 },
            Nesting { sudo: 31, remark: &[0], depth: 64 },
            Nesting { sudo: 31, remark: &[4, 7], depth: 65 },
        ];
        let root = opened.metadata().call_ty();
        let shallowest = nested_call(opened, &nestings[0]);
        let envelope = tests::envelope_of(opened, root, &shallowest);
        for nesting in nestings {
            let call = nested_call(opened, &nesting);
            let (status, required, proven) = Proven::open(envelope.clone(), call);
            if nesting.depth > DEEPEST {
                assert_eq!((status, required), (Status::MetadataNestingTooDeep, tests::UNREPORTED));
                continue;
            }
            assert_eq!(status, Status::Ok);
            let mut cursor = Carrier::of::<ValueCursor>(tests::MARKER);
            // SAFETY: the handle is one init wrote; the output is valid for a write.
            let started = unsafe {
                proof_value::bittensor_metal_metadata_proof_value_cursor_init(
                    proven.handle(),
                    cursor.as_ptr(),
                )
            };
            assert_eq!(started, Status::Ok);
            check_depth(&cursor, nesting.depth);
        }
    }

    #[test]
    fn value_cursor_skip_is_atomic_for_malformed_and_overlapping_output() {
        let opened = Opened::pinned();
        let type_id = total_issuance(opened);
        let mut cursor = Carrier::of::<ValueCursor>(0);
        let mut node = Carrier::of::<CursorNode>(0);
        let mut has_value = 0;
        assert_eq!(type_init(opened, type_id, tests::lent(&FORTY_TWO), &mut cursor), Status::Ok);
        assert_eq!(next(&mut cursor, &mut node, &mut has_value), Status::Ok);
        let mut skipped = tests::MARKER;
        assert_eq!((skip(&mut cursor, &mut skipped), skipped), (Status::Ok, runtime::TRUE));
        assert_eq!(next(&mut cursor, &mut node, &mut has_value), Status::Ok);
        assert_eq!(has_value, runtime::FALSE);
        let mut short = Carrier::of::<ValueCursor>(0);
        assert_eq!(type_init(opened, type_id, tests::lent(&[1]), &mut short), Status::Ok);
        assert_eq!(next(&mut short, &mut node, &mut has_value), Status::Ok);
        assert_eq!(has_value, runtime::TRUE);
        let before = short.clone();
        assert_eq!(skip(&mut short, &mut skipped), Status::MetadataMalformed);
        assert_eq!(short, before);
        let cursor_before = cursor.clone();
        let mut aliased_has_value = tests::MARKER;
        // SAFETY: the node output aliases the cursor, which the export rejects before writing.
        let aliased = unsafe {
            bittensor_metal_metadata_value_cursor_next(
                cursor.as_ptr(),
                cursor.as_ptr(),
                Some(NonNull::from(&mut aliased_has_value)),
            )
        };
        assert_eq!((aliased, aliased_has_value), (Status::OverlappingRanges, tests::MARKER));
        assert_eq!(cursor, cursor_before);
    }

    #[test]
    fn value_cursor_next_is_atomic_when_the_current_node_is_malformed() {
        let opened = Opened::pinned();
        let mut cursor = Carrier::of::<ValueCursor>(0);
        assert_eq!(
            type_init(opened, total_issuance(opened), tests::lent(&[1]), &mut cursor),
            Status::Ok
        );
        let mut first = Carrier::of::<CursorNode>(0);
        let mut has_value = tests::MARKER;
        assert_eq!(
            (next(&mut cursor, &mut first, &mut has_value), has_value),
            (Status::Ok, runtime::TRUE)
        );
        let before = cursor.clone();
        let mut node = Carrier::of::<CursorNode>(tests::MARKER);
        has_value = tests::MARKER;
        assert_eq!(next(&mut cursor, &mut node, &mut has_value), Status::MetadataMalformed);
        assert_eq!(
            (cursor, node, has_value),
            (before, Carrier::of::<CursorNode>(tests::MARKER), tests::MARKER)
        );
    }

    #[test]
    fn value_cursor_next_many_reports_chunks_and_exact_completion_atomically() {
        let opened = Opened::pinned();
        let type_id = account(opened);
        let encoded = [0_u8; ACCOUNT_BYTES];
        let mut cursor = Carrier::of::<ValueCursor>(0);
        let mut nodes = Carrier::filled(node_offset(ACCOUNT_NODES), 0);
        let mut batch = Batch { written: UNTOUCHED_WORD, done: tests::MARKER };
        assert_eq!(type_init(opened, type_id, tests::lent(&encoded), &mut cursor), Status::Ok);
        assert_eq!(next_many(&mut cursor, &mut nodes, 0, BATCH, &mut batch), Status::Ok);
        assert_eq!(batch, Batch { written: BATCH, done: runtime::FALSE });
        assert_eq!(next_many(&mut cursor, &mut nodes, BATCH, BATCH, &mut batch), Status::Ok);
        assert_eq!(batch, Batch { written: BATCH, done: runtime::TRUE });
        assert_eq!(type_init(opened, type_id, tests::lent(&encoded), &mut cursor), Status::Ok);
        assert_eq!(next_many(&mut cursor, &mut nodes, 0, ACCOUNT_NODES, &mut batch), Status::Ok);
        assert_eq!(batch, Batch { written: ACCOUNT_NODES, done: runtime::TRUE });
        let mut malformed = Carrier::of::<ValueCursor>(0);
        let short = encoded.split_last().unwrap().1;
        assert_eq!(type_init(opened, type_id, tests::lent(short), &mut malformed), Status::Ok);
        let malformed_before = malformed.clone();
        let untouched = Batch { written: UNTOUCHED_WORD, done: tests::MARKER };
        batch = untouched;
        let failed = next_many(&mut malformed, &mut nodes, 0, ACCOUNT_NODES, &mut batch);
        assert_eq!((failed, batch), (Status::MetadataMalformed, untouched));
        assert_eq!(malformed, malformed_before);
    }

    #[test]
    fn value_cursor_next_many_rejects_scratch_over_its_cursor() {
        let opened = Opened::pinned();
        let encoded = [0_u8; ACCOUNT_BYTES];
        let mut cursor = Carrier::of::<ValueCursor>(0);
        assert_eq!(
            type_init(opened, account(opened), tests::lent(&encoded), &mut cursor),
            Status::Ok
        );
        let before = cursor.clone();
        let mut written = UNTOUCHED_WORD;
        let mut done = tests::MARKER;
        let scratch =
            CursorNodeMutSlice { ptr: cursor.as_ptr::<CursorNode>().unwrap().as_ptr(), len: 1 };
        // SAFETY: the scratch aliases the cursor, which the export rejects before writing.
        let status = unsafe {
            bittensor_metal_metadata_value_cursor_next_many(
                cursor.as_ptr(),
                scratch,
                Some(NonNull::from(&mut written)),
                Some(NonNull::from(&mut done)),
            )
        };
        assert_eq!(
            (status, written, done),
            (Status::OverlappingRanges, UNTOUCHED_WORD, tests::MARKER)
        );
        assert_eq!(cursor, before);
    }

    #[test]
    fn value_cursor_next_many_rejects_outputs_and_input_inside_the_scratch() {
        let opened = Opened::pinned();
        let type_id = account(opened);
        let input = [0_u8; ACCOUNT_BYTES];
        for alias in 0..3_u8 {
            let mut staging = Carrier::filled(node_offset(ACCOUNT_NODES), tests::MARKER);
            let encoded = if alias == 2 {
                staging.bytes_mut().get_mut(..ACCOUNT_BYTES).unwrap().fill(0);
                Slice { ptr: staging.as_ptr::<u8>().unwrap().as_ptr(), len: ACCOUNT_BYTES }
            } else {
                tests::lent(&input)
            };
            let mut initial = Carrier::of::<ValueCursor>(0);
            assert_eq!(type_init(opened, type_id, encoded, &mut initial), Status::Ok);
            let initial_before = initial.clone();
            let staging_before = staging.clone();
            let mut written = UNTOUCHED_WORD;
            let mut done = tests::MARKER;
            let written_out =
                if alias == 0 { staging.as_ptr() } else { Some(NonNull::from(&mut written)) };
            let done_out =
                if alias == 1 { staging.as_ptr() } else { Some(NonNull::from(&mut done)) };
            let first = staging.as_ptr::<CursorNode>().unwrap();
            let scratch = CursorNodeMutSlice { ptr: first.as_ptr(), len: ACCOUNT_NODES };
            // SAFETY: every buffer outlives the call; the aliased output is rejected unwritten.
            let status = unsafe {
                bittensor_metal_metadata_value_cursor_next_many(
                    initial.as_ptr(),
                    scratch,
                    written_out,
                    done_out,
                )
            };
            assert_eq!(status, Status::OverlappingRanges);
            assert_eq!((initial, staging), (initial_before, staging_before));
            assert_eq!((written, done), (UNTOUCHED_WORD, tests::MARKER));
        }
    }

    #[test]
    fn value_cursor_next_many_matches_single_steps_with_poisoned_inactive_frames() {
        let opened = Opened::pinned();
        let encoded = [0_u8; ACCOUNT_BYTES];
        let mut bulk = Carrier::of::<ValueCursor>(0);
        assert_eq!(
            type_init(opened, account(opened), tests::lent(&encoded), &mut bulk),
            Status::Ok
        );
        bulk.bytes_mut().get_mut(SECOND_FRAME..KINDS).unwrap().fill(POISON_FRAME_BYTE);
        let mut single = bulk.clone();
        let mut bulk_nodes = Carrier::filled(node_offset(BATCH), 0);
        let mut batch = Batch { written: 0, done: runtime::TRUE };
        assert_eq!(next_many(&mut bulk, &mut bulk_nodes, 0, BATCH, &mut batch), Status::Ok);
        assert_eq!(batch, Batch { written: BATCH, done: runtime::FALSE });
        let mut single_nodes = Carrier::filled(node_offset(BATCH), 0);
        for index in 0..BATCH {
            let mut has_value = runtime::FALSE;
            let node = single_nodes.at::<CursorNode>(node_offset(index));
            let flag = Some(NonNull::from(&mut has_value));
            // SAFETY: every buffer outlives the call.
            let stepped =
                unsafe { bittensor_metal_metadata_value_cursor_next(single.as_ptr(), node, flag) };
            assert_eq!((stepped, has_value), (Status::Ok, runtime::TRUE));
        }
        assert_eq!((single, single_nodes), (bulk, bulk_nodes));
    }

    #[test]
    fn value_cursor_rejects_forged_raw_state_without_mutation() {
        let opened = Opened::pinned();
        let mut initial = Carrier::of::<ValueCursor>(0);
        assert_eq!(
            type_init(opened, total_issuance(opened), tests::lent(&FORTY_TWO), &mut initial),
            Status::Ok
        );
        let mut branched = initial.clone();
        let mut node = Carrier::of::<CursorNode>(0);
        let mut has_value = runtime::FALSE;
        assert_eq!(next(&mut branched, &mut node, &mut has_value), Status::Ok);
        let ones = Carrier::of::<ValueCursor>(u8::MAX);
        let mut tagged = ones.clone();
        tagged.put::<u32>(0, cursor::METADATA_VALUE_TAG);
        let mut untagged = initial.clone();
        untagged.put::<u32>(0, 0);
        let mut both = with_byte(&initial, STARTED, 1);
        both.put(CAN_SKIP, 1_u8);
        let mut past = initial.clone();
        past.put::<u32>(POSITION, PAST_THE_VALUE);
        let mut child = branched.clone();
        child.put::<u32>(FRAMES, u32::MAX);
        let forged = [
            ones,
            tagged,
            untagged,
            with_byte(&initial, STARTED, 2),
            with_byte(&branched, CAN_SKIP, 2),
            with_byte(&branched, OPEN_FRAMES, u8::MAX),
            with_byte(&branched, KINDS, 0b111),
            both,
            past,
            child,
        ];
        for state in &forged {
            expect_invalid(state);
        }
    }

    #[test]
    fn value_cursor_rejects_forged_owner_addresses() {
        let opened = Opened::of(subtensor_metadata::METADATA);
        let mut copied = Carrier::copied(opened.handle_bytes());
        let mut initial = Carrier::of::<ValueCursor>(0);
        assert_eq!(
            type_init(&opened, total_issuance(&opened), tests::lent(&FORTY_TWO), &mut initial),
            Status::Ok
        );
        let copy_address = copied.as_ptr::<u8>().unwrap().expose_provenance().get();
        for word in [0, opened.address().wrapping_add(1), copy_address] {
            let mut forged = initial.clone();
            forged.put::<usize>(WALK_OWNER, word);
            expect_invalid(&forged);
        }
    }

    #[test]
    fn value_cursor_rejects_a_forged_indexed_child_range() {
        let opened = Opened::pinned();
        let encoded = [0_u8; ACCOUNT_BYTES];
        let mut cursor = Carrier::of::<ValueCursor>(0);
        assert_eq!(
            type_init(opened, account(opened), tests::lent(&encoded), &mut cursor),
            Status::Ok
        );
        let mut node = Carrier::of::<CursorNode>(0);
        let mut has_value = runtime::FALSE;
        assert_eq!(next(&mut cursor, &mut node, &mut has_value), Status::Ok);
        cursor.put::<u32>(FRAMES, u32::MAX);
        cursor.put::<u32>(FIRST_REMAINING, FORGED_REMAINING);
        expect_invalid(&cursor);
    }

    #[test]
    fn pallet_inits_start_on_events_and_errors_and_reject_unknown_pallets() {
        let opened = Opened::pinned();
        let mut cursor = Carrier::of::<ValueCursor>(tests::MARKER);
        // SAFETY: every buffer outlives the call; the handle is one init wrote.
        let event = unsafe {
            bittensor_metal_metadata_value_cursor_event_init(
                opened.handle(),
                tests::lent(b"System"),
                tests::lent(&[]),
                cursor.as_ptr(),
            )
        };
        assert_eq!(event, Status::Ok);
        // SAFETY: as above.
        let error = unsafe {
            bittensor_metal_metadata_value_cursor_pallet_error_init(
                opened.handle(),
                tests::lent(b"Balances"),
                tests::lent(&[]),
                cursor.as_ptr(),
            )
        };
        assert_eq!(error, Status::Ok);
        let mut untouched = Carrier::of::<ValueCursor>(tests::MARKER);
        // SAFETY: as above.
        let absent = unsafe {
            bittensor_metal_metadata_value_cursor_event_init(
                opened.handle(),
                tests::lent(b"NoSuchPallet"),
                tests::lent(&[]),
                untouched.as_ptr(),
            )
        };
        assert_eq!(
            (absent, untouched),
            (Status::MetadataUnknownObject, Carrier::of::<ValueCursor>(tests::MARKER))
        );
    }

    #[test]
    fn storage_and_runtime_api_inits_reject_unknown_items() {
        let opened = Opened::pinned();
        let parent_hash = [7_u8; 32];
        let mut cursor = Carrier::of::<ValueCursor>(tests::MARKER);
        assert_eq!(
            storage_init(opened, b"System", b"ParentHash", &parent_hash, &mut cursor),
            Status::Ok
        );
        drain(&mut cursor, &parent_hash);
        let mut unknown = Carrier::of::<ValueCursor>(tests::MARKER);
        let absent_entry = storage_init(opened, b"System", b"Absent", &[], &mut unknown);
        assert_eq!(
            (absent_entry, &unknown),
            (Status::RuntimeUnknownStorageEntry, &Carrier::of::<ValueCursor>(tests::MARKER))
        );
        let absent_method = api_init(opened, b"AccountNonceApi", b"Absent", &[], &mut unknown);
        assert_eq!(
            (absent_method, &unknown),
            (Status::RuntimeUnknownApiMethod, &Carrier::of::<ValueCursor>(tests::MARKER))
        );
    }

    #[test]
    fn constant_init_lends_its_encoding_and_rejects_unknown_constants() {
        let opened = Opened::pinned();
        let mut cursor = Carrier::of::<ValueCursor>(tests::MARKER);
        let mut encoded = Slice { ptr: ptr::null(), len: 0 };
        assert_eq!(constant_init(opened, b"Version", &mut cursor, &mut encoded), Status::Ok);
        let expected = opened.metadata().constant_value(b"System", b"Version").unwrap().encoded;
        assert_eq!((encoded.ptr, encoded.len), (expected.as_ptr(), expected.len()));
        drain(&mut cursor, expected);
        let mut unknown = Carrier::of::<ValueCursor>(tests::MARKER);
        let mut untouched = Slice { ptr: ptr::null(), len: 0 };
        let absent = constant_init(opened, b"Absent", &mut unknown, &mut untouched);
        assert_eq!((absent, untouched.len), (Status::RuntimeUnknownConstant, 0));
        assert_eq!(unknown, Carrier::of::<ValueCursor>(tests::MARKER));
    }

    #[test]
    fn view_function_results_traverse_their_exact_types() {
        let opened = Opened::pinned();
        let response = [1_u8];
        let mut cursor = Carrier::of::<ValueCursor>(tests::MARKER);
        // SAFETY: every buffer outlives the call; the handle is one init wrote.
        let null = unsafe {
            bittensor_metal_metadata_value_cursor_view_function_result_init(
                opened.handle(),
                None,
                tests::lent(&response),
                cursor.as_ptr(),
            )
        };
        assert_eq!(
            (null, &cursor),
            (Status::InvalidArgument, &Carrier::of::<ValueCursor>(tests::MARKER))
        );
        let mut function = MetadataViewFunction {
            pallet_name: tests::lent(b"Proxy"),
            function_name: tests::lent(b"is_superset"),
        };
        let aliased = NonNull::from(&mut function);
        // SAFETY: the cursor aliases the name pair, which the export rejects before writing.
        let overlapping = unsafe {
            bittensor_metal_metadata_value_cursor_view_function_result_init(
                opened.handle(),
                Some(aliased),
                tests::lent(&response),
                Some(aliased.cast()),
            )
        };
        assert_eq!(overlapping, Status::OverlappingRanges);
        assert_eq!(function.function_name.ptr, b"is_superset".as_ptr());
        for name in [b"is_superset".as_slice(), b"check_permissions"] {
            assert_eq!(view_init(opened, name, &response, &mut cursor), Status::Ok);
            drain(&mut cursor, &response);
        }
        let mut unknown = Carrier::of::<ValueCursor>(tests::MARKER);
        let absent = view_init(opened, b"Absent", &response, &mut unknown);
        assert_eq!(
            (absent, unknown),
            (Status::RuntimeUnknownViewFunction, Carrier::of::<ValueCursor>(tests::MARKER))
        );
    }

    #[test]
    fn external_runtime_responses_traverse_their_exact_metadata_types() {
        let opened = Opened::of(SPEC_432);
        let mut cursor = Carrier::of::<ValueCursor>(0);
        for row in regression::RUNTIME_DECODE.rows() {
            let response = hex(&row, "response");
            let status = if text(&row, "source") == b"storage" {
                storage_init(
                    &opened,
                    text(&row, "pallet"),
                    text(&row, "entry"),
                    &response,
                    &mut cursor,
                )
            } else {
                api_init(&opened, text(&row, "api"), text(&row, "method"), &response, &mut cursor)
            };
            assert_eq!(status, Status::Ok);
            drain(&mut cursor, &response);
        }
        for row in regression::EVENT_RECORD.rows() {
            let events = hex(&row, "events");
            assert_eq!(
                storage_init(&opened, b"System", b"Events", &events, &mut cursor),
                Status::Ok
            );
            drain(&mut cursor, &events);
        }
    }

    #[test]
    fn a_type_beyond_the_registry_is_rejected_before_any_record() {
        let opened = Opened::pinned();
        let encoded = [0_u8; ACCOUNT_BYTES];
        let mut cursor = Carrier::of::<ValueCursor>(tests::MARKER);
        let status = type_init(opened, u32::MAX, tests::lent(&encoded), &mut cursor);
        assert_eq!(status, Status::RuntimeUnknownType);
        assert_eq!(cursor.bytes_mut(), Carrier::of::<ValueCursor>(tests::MARKER).bytes_mut());
    }

    #[test]
    fn compact_unit_consumes_exactly_zero_bytes() {
        let opened = Opened::pinned();
        let mut cursor = Carrier::of::<ValueCursor>(0);
        let empty = Slice { ptr: ptr::null(), len: 0 };
        assert_eq!(type_init(opened, COMPACT_UNIT_TYPE, empty, &mut cursor), Status::Ok);
        let mut node = Carrier::of::<CursorNode>(tests::MARKER);
        let mut has_value = runtime::FALSE;
        assert_eq!(
            (next(&mut cursor, &mut node, &mut has_value), has_value),
            (Status::Ok, runtime::TRUE)
        );
        let unit = node_at(&mut node, 0);
        assert_eq!(
            (unit.type_id, unit.value.kind, unit.encoded.len),
            (COMPACT_UNIT_TYPE, node::KIND_COMPACT, 0)
        );
        // SAFETY: the kind is a compact, whose payload is its integer.
        assert_eq!(unsafe { unit.value.payload.compact_le }, [0; 16]);
        assert_eq!(
            (next(&mut cursor, &mut node, &mut has_value), has_value),
            (Status::Ok, runtime::FALSE)
        );
    }

    #[test]
    fn invalid_upstream_bit_store_and_order_definitions_do_not_publish_nodes() {
        let sets = bit_sequence::INVALID_METADATA;
        // `metadata`'s bit-sequence suite opens every set; the exports take a store admitted for
        // the encode to refuse and an order refused at admission.
        for id in ["v16-store-bool", "v16-order-missing"] {
            let index = sets.rows().position(|row| row.get("id").unwrap().as_str() == id).unwrap();
            let (row, source) =
                tests::bit_metadata(sets, bit_sequence::INVALID_METADATA_PATCHES, index);
            if row.get("failure").unwrap().as_str() == "admission_malformed" {
                let mut required = UNTOUCHED_WORD;
                let mut handle = Some(NonNull::<Metadata>::dangling());
                // SAFETY: the bytes outlive the call and the outputs are valid for writes.
                let status = unsafe {
                    crate::metadata::open::bittensor_metal_metadata_init(
                        tests::lent(&source),
                        MutSlice { ptr: ptr::null_mut(), len: 0 },
                        Some(NonNull::from(&mut required)),
                        Some(NonNull::from(&mut handle)),
                    )
                };
                assert_eq!(status, Status::MetadataMalformed);
                assert_eq!((required, handle), (UNTOUCHED_WORD, Some(NonNull::dangling())));
                continue;
            }
            assert_eq!(row.get("failure").unwrap().as_str(), "malformed");
            let opened = Opened::owning(source);
            let type_id = u32::try_from(tests::unsigned(&row, "type_id")).unwrap();
            let mut cursor = Carrier::of::<ValueCursor>(0);
            let encoded = [4_u8, 1];
            assert_eq!(type_init(&opened, type_id, tests::lent(&encoded), &mut cursor), Status::Ok);
            let before = cursor.clone();
            let mut node = Carrier::of::<CursorNode>(tests::MARKER);
            let mut has_value = tests::MARKER;
            let stepped = next(&mut cursor, &mut node, &mut has_value);
            assert_eq!((stepped, has_value), (Status::MetadataMalformed, tests::MARKER));
            assert_eq!((&cursor, &node), (&before, &Carrier::of::<CursorNode>(tests::MARKER)));
            let mut batch = Batch { written: UNTOUCHED_WORD, done: tests::MARKER };
            let batched = next_many(&mut cursor, &mut node, 0, 1, &mut batch);
            assert_eq!(
                (batched, batch.written, batch.done),
                (Status::MetadataMalformed, UNTOUCHED_WORD, tests::MARKER)
            );
            assert_eq!((&cursor, &node), (&before, &Carrier::of::<CursorNode>(tests::MARKER)));
            let mut output = Carrier::filled(8, tests::MARKER);
            let mut encoder = Carrier::of::<ValueEncoderCursor>(0);
            let room = MutSlice { ptr: tests::raw(output.at::<u8>(0)), len: 8 };
            // SAFETY: the handle is one init wrote, the output stays lent to the encoder, and the
            // cursor is valid for a write.
            let started = unsafe {
                encoder::bittensor_metal_metadata_value_encoder_cursor_type_init(
                    opened.handle(),
                    type_id,
                    room,
                    encoder.as_ptr(),
                )
            };
            assert_eq!(started, Status::Ok);
            let encoder_before = encoder.clone();
            let bits = [1_u8];
            let input = BitSequenceInput { bit_len: 1, bytes: tests::lent(&bits) };
            let mut written = UNTOUCHED_WORD;
            // SAFETY: the encoder is one init wrote, its output is still lent, and the input and
            // the size output outlive the call.
            let pushed = unsafe {
                encoder::bittensor_metal_metadata_value_encoder_cursor_bit_sequence_push(
                    encoder.as_ptr(),
                    Some(NonNull::from(&input)),
                    Some(NonNull::from(&mut written)),
                )
            };
            assert_eq!((pushed, written), (Status::RuntimeEncodeMismatch, UNTOUCHED_WORD));
            assert_eq!((encoder, output), (encoder_before, Carrier::filled(8, tests::MARKER)));
        }
    }
}
