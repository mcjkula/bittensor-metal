//! The cursors over a Shield transaction: value cursors over its outer extension and implicit
//! values and its outer call, and type path cursors over its outer proof's types.

use core::ptr::{self, NonNull};

use metadata::cursor::progress::Progress;
use metadata::decode::QueryError;
use metadata::proof::parts;
use metadata::registry::TypeId;
use metadata::registry::path::Path;

use crate::metadata::cursor::TypePathWalk;
use crate::metadata::node::{CursorNode, CursorNodeMutSlice, UninitCursorNode};
use crate::metadata::path;
use crate::metadata::walk::{self, StepAction};
use crate::range::{Extent, Separated};
use crate::shield::handle::{self, AdmittedShield};
use crate::shield::{ShieldEncryptedTransaction, ShieldTransaction};
use crate::slice::{self, MutSlice, Slice};
use crate::status::Status;
use crate::{admission, runtime};

/// Bytes of `BittensorMetalShieldTransactionValueCursor`.
pub const SHIELD_TRANSACTION_VALUE_CURSOR_BYTES: usize = 600;

/// Bytes of `BittensorMetalShieldTransactionTypePathCursor`.
pub const SHIELD_TRANSACTION_TYPE_PATH_CURSOR_BYTES: usize = 24;

/// Alignment of both Shield transaction cursor carriers.
const CURSOR_ALIGNMENT: usize = 8;

/// Words of a value cursor carrier.
const VALUE_CURSOR_WORDS: usize = SHIELD_TRANSACTION_VALUE_CURSOR_BYTES / size_of::<*const ()>();

/// Words of a type path cursor carrier.
const TYPE_PATH_CURSOR_WORDS: usize =
    SHIELD_TRANSACTION_TYPE_PATH_CURSOR_BYTES / size_of::<*const ()>();

/// The tag of a value cursor over a Shield transaction.
const VALUE_TAG: u32 = 0x5356_4354;

/// The tag of a type path cursor over a Shield transaction.
const TYPE_PATH_TAG: u32 = 0x5354_5043;

/// Value source selector for the outer call.
const CALL: u32 = 0;

/// Value source selector for an outer extension's explicit value.
const EXTENSION: u32 = 1;

/// Value source selector for an outer extension's implicit value.
const IMPLICIT: u32 = 2;

/// Bytes after a value walk's fields, up to the alignment.
const VALUE_TAIL: usize = if size_of::<usize>() == size_of::<u64>() { 4 } else { 0 };

/// The header's `BittensorMetalShieldTransactionValueCursor`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C, align(8))]
pub struct ShieldTransactionValueCursor {
    /// The storage, in words that keep the provenance of the addresses they hold.
    storage: [*const (); VALUE_CURSOR_WORDS],
}

/// The header's `BittensorMetalShieldTransactionTypePathCursor`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C, align(8))]
pub struct ShieldTransactionTypePathCursor {
    /// The storage, in words that keep the provenance of the address they hold.
    storage: [*const (); TYPE_PATH_CURSOR_WORDS],
}

/// A value cursor over a Shield transaction stored inside a cursor carrier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
struct ShieldValueWalk {
    /// Names this state.
    tag: u32,
    /// Zero.
    reserved: u32,
    /// The Shield transaction.
    owner: *const u8,
    /// The extension, zero for the outer call.
    index: u32,
    /// [`CALL`], [`EXTENSION`] or [`IMPLICIT`].
    source: u32,
    /// The first byte of the value it walks.
    value: *const u8,
    /// Bytes of the value.
    value_len: usize,
    /// Where the walk is.
    progress: Progress,
    /// The bytes up to the alignment, kept zero.
    tail: [u8; VALUE_TAIL],
}

const _: () = assert!(
    size_of::<ShieldTransactionValueCursor>() == SHIELD_TRANSACTION_VALUE_CURSOR_BYTES
        && align_of::<ShieldTransactionValueCursor>() == CURSOR_ALIGNMENT
        && size_of::<ShieldTransactionTypePathCursor>()
            == SHIELD_TRANSACTION_TYPE_PATH_CURSOR_BYTES
        && align_of::<ShieldTransactionTypePathCursor>() == CURSOR_ALIGNMENT
        && size_of::<ShieldValueWalk>()
            == 4 * size_of::<u32>() + 3 * size_of::<usize>() + size_of::<Progress>() + VALUE_TAIL
        && size_of::<ShieldValueWalk>() <= SHIELD_TRANSACTION_VALUE_CURSOR_BYTES
        && align_of::<ShieldValueWalk>() <= align_of::<ShieldTransactionValueCursor>()
        && size_of::<TypePathWalk>() <= SHIELD_TRANSACTION_TYPE_PATH_CURSOR_BYTES
        && align_of::<TypePathWalk>() <= align_of::<ShieldTransactionTypePathCursor>(),
    "the Shield cursors have the header's layout",
);

impl ShieldValueWalk {
    /// Initializes the walk directly in `out` without staging a full walk on the stack.
    ///
    /// # Safety
    ///
    /// `out` is aligned, writable and separated from every other buffer of the call.
    unsafe fn write_start(
        output: NonNull<ShieldTransactionValueCursor>,
        owner: *const u8,
        source: u32,
        index: u32,
        value: &[u8],
        type_id: TypeId,
    ) {
        let _: usize = owner.expose_provenance();
        // SAFETY: the caller guarantees `out` is aligned and writable for the full carrier.
        unsafe { output.write_bytes(0, 1) };
        let mut walk_ptr = output.cast::<Self>();
        // SAFETY: every byte of `out` is initialized to zero, which is valid for every field,
        // and the walk fits `ShieldTransactionValueCursor` at its alignment (asserted).
        let walk = unsafe { walk_ptr.as_mut() };
        walk.tag = VALUE_TAG;
        walk.owner = owner;
        walk.index = index;
        walk.source = source;
        walk.value = value.as_ptr();
        walk.value_len = value.len();
        walk.progress.write_root_zeroed(type_id);
    }

    /// Returns the address of the Shield transaction, with the provenance exposed there.
    fn owner(&self) -> *const u8 {
        ptr::with_exposed_provenance(self.owner.addr())
    }

    /// Zeros the reserved tail after a successful step.
    const fn clear_tail(&mut self) {
        self.tail = [0; VALUE_TAIL];
    }
}

/// Starts a value cursor over the outer extension value at `extension_index`.
///
/// # Safety
///
/// `carrier`, when not null and aligned, addresses a Shield transaction the init export wrote,
/// whose buffers stay; `out_cursor`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_shield_transaction_outer_extension_value_cursor_init(
    carrier: Option<NonNull<ShieldTransaction>>,
    extension_index: usize,
    out_cursor: Option<NonNull<ShieldTransactionValueCursor>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { extension_init(carrier, extension_index, out_cursor, EXTENSION) })
}

/// Starts a value cursor over the outer implicit value at `extension_index`.
///
/// # Safety
///
/// As [`bittensor_metal_shield_transaction_outer_extension_value_cursor_init`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_shield_transaction_outer_implicit_value_cursor_init(
    carrier: Option<NonNull<ShieldTransaction>>,
    extension_index: usize,
    out_cursor: Option<NonNull<ShieldTransactionValueCursor>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { extension_init(carrier, extension_index, out_cursor, IMPLICIT) })
}

/// Starts a value cursor over the outer call of an encrypted transaction.
///
/// # Safety
///
/// `carrier`, when not null and aligned, addresses an encrypted Shield transaction, whose
/// buffers stay; `out_cursor`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_shield_encrypted_transaction_outer_call_value_cursor_init(
    carrier: Option<NonNull<ShieldEncryptedTransaction>>,
    output_cursor: Option<NonNull<ShieldTransactionValueCursor>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { encrypted_outer_call_value_cursor_init(carrier, output_cursor) })
}

/// [`bittensor_metal_shield_encrypted_transaction_outer_call_value_cursor_init`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_shield_encrypted_transaction_outer_call_value_cursor_init`].
unsafe fn encrypted_outer_call_value_cursor_init(
    carrier: Option<NonNull<ShieldEncryptedTransaction>>,
    output_cursor: Option<NonNull<ShieldTransactionValueCursor>>,
) -> Result<(), Status> {
    let output = slice::aligned(output_cursor).map_err(Status::pointer)?;
    // SAFETY: the caller guarantees an encrypted Shield transaction.
    let (shield, _) = unsafe {
        handle::admit_encrypted(carrier.map(NonNull::cast), [Extent::pointee(output_cursor)], [])
    }?;
    // SAFETY: the transaction's buffers stay as init and encrypt left them.
    unsafe { write_start(&shield, CALL, 0, output) }
}

/// Starts a type path cursor over `type_id` of the outer proof.
///
/// # Safety
///
/// `carrier`, when not null and aligned, addresses a Shield transaction the init export wrote,
/// whose buffers stay; `output_cursor`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_shield_transaction_outer_type_path_cursor_type_init(
    carrier: Option<NonNull<ShieldTransaction>>,
    type_id: u32,
    output_cursor: Option<NonNull<ShieldTransactionTypePathCursor>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { outer_type_path_cursor_init(carrier, type_id, output_cursor) })
}

/// [`bittensor_metal_shield_transaction_outer_type_path_cursor_type_init`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_shield_transaction_outer_type_path_cursor_type_init`].
unsafe fn outer_type_path_cursor_init(
    carrier: Option<NonNull<ShieldTransaction>>,
    type_id: u32,
    output_cursor: Option<NonNull<ShieldTransactionTypePathCursor>>,
) -> Result<(), Status> {
    let output = slice::aligned(output_cursor).map_err(Status::pointer)?;
    // SAFETY: the caller guarantees a Shield transaction the init export wrote.
    let (shield, _) = unsafe {
        handle::admit_review(carrier.map(NonNull::cast), [Extent::pointee(output_cursor)], [])
    }?;
    // SAFETY: as above.
    unsafe { path_init(&shield, type_id, output) }
}

/// As [`bittensor_metal_shield_transaction_outer_type_path_cursor_type_init`], over an encrypted
/// transaction.
///
/// # Safety
///
/// As [`bittensor_metal_shield_encrypted_transaction_outer_call_value_cursor_init`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_shield_encrypted_transaction_outer_call_type_path_cursor_type_init(
    carrier: Option<NonNull<ShieldEncryptedTransaction>>,
    type_id: u32,
    output_cursor: Option<NonNull<ShieldTransactionTypePathCursor>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        encrypted_outer_call_type_path_cursor_init(carrier, type_id, output_cursor)
    })
}

/// [`bittensor_metal_shield_encrypted_transaction_outer_call_type_path_cursor_type_init`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_shield_encrypted_transaction_outer_call_type_path_cursor_type_init`].
unsafe fn encrypted_outer_call_type_path_cursor_init(
    carrier: Option<NonNull<ShieldEncryptedTransaction>>,
    type_id: u32,
    output_cursor: Option<NonNull<ShieldTransactionTypePathCursor>>,
) -> Result<(), Status> {
    let output = slice::aligned(output_cursor).map_err(Status::pointer)?;
    // SAFETY: the caller guarantees an encrypted Shield transaction.
    let (shield, _) = unsafe {
        handle::admit_encrypted(carrier.map(NonNull::cast), [Extent::pointee(output_cursor)], [])
    }?;
    // SAFETY: as above.
    unsafe { path_init(&shield, type_id, output) }
}

/// Writes the next segment of a type path cursor to `output_segment`, and whether there was one to
/// `output_has_value`.
///
/// # Safety
///
/// `cursor`, when not null and aligned, is a cursor an init export wrote, whose transaction is
/// unchanged; the out-parameters, when not null, are valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_shield_transaction_type_path_cursor_next(
    cursor: Option<NonNull<ShieldTransactionTypePathCursor>>,
    output_segment: Option<NonNull<Slice>>,
    output_has_value: Option<NonNull<u8>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { type_path_cursor_next(cursor, output_segment, output_has_value) })
}

/// [`bittensor_metal_shield_transaction_type_path_cursor_next`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_shield_transaction_type_path_cursor_next`].
unsafe fn type_path_cursor_next(
    cursor: Option<NonNull<ShieldTransactionTypePathCursor>>,
    output_segment: Option<NonNull<Slice>>,
    output_has_value: Option<NonNull<u8>>,
) -> Result<(), Status> {
    let mut carrier = slice::aligned(cursor).map_err(Status::pointer)?.cast::<TypePathWalk>();
    // SAFETY: the carrier is admitted aligned and readable; every field of the walk takes
    // every bit pattern.
    let state = unsafe { carrier.as_ref() };
    let segment_output = slice::aligned(output_segment).map_err(Status::pointer)?;
    let has_value = admission::admitted(output_has_value)?;
    if state.tag() != TYPE_PATH_TAG {
        return Err(Status::InvalidArgument);
    }
    let writable = [
        Extent::pointee(cursor),
        Extent::pointee(output_segment),
        Extent::pointee(output_has_value),
    ];
    let owner = NonNull::new(state.owner().cast_mut());
    // SAFETY: the caller guarantees the walk's transaction is one the init export wrote.
    let (shield, _) = unsafe { handle::admit_review(owner, writable, []) }?;
    // SAFETY: the signing transaction, its proof transaction and the outer values stay as
    // init left them.
    let _ = unsafe { shield.outer_bounds(shield.outer_extension_count()?) }?;
    // SAFETY: as above.
    let leaf_view = unsafe { shield.signing().leaf_view() }?;
    let step =
        path::stepped_with(&leaf_view, state, Status::InvalidArgument, Status::MetadataMalformed)?;
    let (published, flag) = match step.segment {
        Some(text) => (text, runtime::TRUE),
        None => (Slice { ptr: ptr::null(), len: 0 }, runtime::FALSE),
    };
    // SAFETY: the out-parameters are admitted and separated from every buffer.
    unsafe { admission::put(segment_output, published) };
    // SAFETY: as above.
    unsafe { admission::put(has_value, flag) };
    // SAFETY: the carrier is admitted aligned, separated from every buffer and writable.
    unsafe { carrier.as_mut() }.advance(step.index);
    Ok(())
}

/// Writes the next node of a value cursor to `out_node`, and whether there was one to
/// `out_has_value`.
///
/// # Safety
///
/// `cursor`, when not null and aligned, is a cursor an init export wrote, whose transaction is
/// unchanged; the out-parameters, when not null, are valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_shield_transaction_value_cursor_next(
    cursor: Option<NonNull<ShieldTransactionValueCursor>>,
    out_node: Option<NonNull<CursorNode>>,
    out_has_value: Option<NonNull<u8>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        walk::cursor_next(
            cursor.map(NonNull::cast),
            SHIELD_TRANSACTION_VALUE_CURSOR_BYTES,
            out_node,
            out_has_value,
            step_shield,
        )
    })
}

/// Writes up to the scratch's nodes of a value cursor to `scratch_nodes`, their number to
/// `out_written`, and whether the walk is done to `out_done`.
///
/// # Safety
///
/// As [`bittensor_metal_shield_transaction_value_cursor_next`]; the scratch, when its pointer is
/// not null, is writable for its length.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_shield_transaction_value_cursor_next_many(
    cursor: Option<NonNull<ShieldTransactionValueCursor>>,
    scratch_nodes: CursorNodeMutSlice,
    out_written: Option<NonNull<usize>>,
    out_done: Option<NonNull<u8>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        walk::cursor_next_many(
            cursor.map(NonNull::cast),
            SHIELD_TRANSACTION_VALUE_CURSOR_BYTES,
            scratch_nodes,
            out_written,
            out_done,
            step_shield_many,
        )
    })
}

/// Skips the children of a value cursor's last node, and writes whether it had any to
/// `out_skipped`.
///
/// # Safety
///
/// As [`bittensor_metal_shield_transaction_value_cursor_next`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_shield_transaction_value_cursor_skip(
    cursor: Option<NonNull<ShieldTransactionValueCursor>>,
    out_skipped: Option<NonNull<u8>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        walk::cursor_skip(
            cursor.map(NonNull::cast),
            SHIELD_TRANSACTION_VALUE_CURSOR_BYTES,
            out_skipped,
            step_shield,
        )
    })
}

/// Starts a value cursor over an outer extension or implicit value.
///
/// # Safety
///
/// As [`bittensor_metal_shield_transaction_outer_extension_value_cursor_init`].
unsafe fn extension_init(
    carrier: Option<NonNull<ShieldTransaction>>,
    extension_index: usize,
    out_cursor: Option<NonNull<ShieldTransactionValueCursor>>,
    source: u32,
) -> Result<(), Status> {
    let output = slice::aligned(out_cursor).map_err(Status::pointer)?;
    // SAFETY: the caller guarantees a Shield transaction the init export wrote.
    let (shield, _) = unsafe {
        handle::admit_review(carrier.map(NonNull::cast), [Extent::pointee(out_cursor)], [])
    }?;
    let index = u32::try_from(extension_index).map_err(|_narrowed| Status::InvalidArgument)?;
    // SAFETY: the transaction's buffers stay as init left them.
    unsafe { write_start(&shield, source, index, output) }
}

/// Starts a type path walk once the outer proof has `type_id`.
///
/// # Safety
///
/// The transaction's buffers stay as init left them, and `out` is aligned, writable and
/// separated from every buffer.
unsafe fn path_init(
    shield: &AdmittedShield,
    type_id: u32,
    output: NonNull<ShieldTransactionTypePathCursor>,
) -> Result<(), Status> {
    // SAFETY: the caller's guarantee passes on.
    let _ = unsafe { shield.outer_bounds(shield.outer_extension_count()?) }?;
    // SAFETY: as above.
    let leaf_view = unsafe { shield.signing().leaf_view() }?;
    let _: Path<'_> = leaf_view
        .path(TypeId::new(type_id))
        .map_err(|failure| query_path_status(failure, Status::MetadataProofIncomplete))?;
    let walk = TypePathWalk::new(
        shield.address().as_ptr().cast_const(),
        TYPE_PATH_TAG,
        TypeId::new(type_id),
    );
    // SAFETY: the caller guarantees the carrier is aligned, writable and separated.
    unsafe {
        output.write_bytes(0, 1);
    }
    // SAFETY: `ShieldTransactionTypePathCursor` holds `TypePathWalk` at alignment 8 and `out` is
    // aligned and writable.
    unsafe {
        output.cast::<TypePathWalk>().write(walk);
    }
    Ok(())
}

/// Resolves the type id and encoded bytes for the outer call or outer extension `source` at
/// `index`.
///
/// # Safety
///
/// The transaction's buffers stay as init and encrypt left them.
unsafe fn resolve_source<'call>(
    shield: &AdmittedShield,
    source: u32,
    index: u32,
) -> Result<(TypeId, &'call [u8]), Status> {
    if source == CALL && index == 0 && shield.state() == handle::ENCRYPTED {
        // SAFETY: the caller's guarantee passes on.
        let _ = unsafe { shield.outer_bounds(shield.outer_extension_count()?) }?;
        // SAFETY: as above.
        return Ok((shield.signing().call_ty(), unsafe { shield.outer_call() }));
    }
    if source != EXTENSION && source != IMPLICIT {
        return Err(Status::InvalidArgument);
    }
    let at = usize::try_from(index).map_err(|_widened| Status::InvalidArgument)?;
    let signing = shield.signing();
    let count =
        usize::try_from(signing.extension_count()).map_err(|_widened| Status::InvalidArgument)?;
    // SAFETY: the caller's guarantee passes on.
    let bounds = unsafe { shield.outer_bounds(count) }?;
    // SAFETY: the caller guarantees the proof stays readable.
    let proof = unsafe { signing.proof().bytes() }.map_err(Status::extent)?;
    // SAFETY: the caller guarantees the outer values stay readable.
    let extension = unsafe { shield.extension().bytes() }.map_err(Status::extent)?;
    // SAFETY: as above.
    let implicit = unsafe { shield.implicit().bytes() }.map_err(Status::extent)?;
    let part = if source == IMPLICIT {
        parts::ExtensionPart::Implicit
    } else {
        parts::ExtensionPart::Explicit
    };
    parts::extension_value_at_recorded(
        proof,
        extension,
        implicit,
        bounds,
        signing.verified(),
        at,
        part,
    )
    .map_err(|_unread| Status::InvalidArgument)
}

/// Writes the walk at the start of the value `source` at `index` names directly into `out`.
///
/// # Safety
///
/// The transaction's buffers stay as init and encrypt left them, and `out` is aligned, writable
/// and separated from every buffer.
// reason: stack-frame barrier keeping outer_extension_at locals out of extension_init during
// admit_review_slices on Cortex-M33.
#[inline(never)]
unsafe fn write_start(
    shield: &AdmittedShield,
    source: u32,
    index: u32,
    output: NonNull<ShieldTransactionValueCursor>,
) -> Result<(), Status> {
    // SAFETY: the transaction's buffers stay as init and encrypt left them.
    let (type_id, value) = unsafe { resolve_source(shield, source, index) }?;
    let owner = shield.address().as_ptr().cast_const();
    // SAFETY: the carrier is admitted aligned for the walk, separated from every buffer and
    // writable.
    unsafe { ShieldValueWalk::write_start(output, owner, source, index, value, type_id) };
    Ok(())
}

/// Admits a Shield value cursor and takes `action` on it.
///
/// # Safety
///
/// `carrier` is aligned for [`ShieldTransactionValueCursor`] and readable; `writable` lists every
/// writable buffer.
unsafe fn step_shield(
    carrier: NonNull<u8>,
    writable: &[Extent],
    action: StepAction,
) -> Result<bool, Status> {
    let carrier = carrier.cast::<ShieldTransactionValueCursor>();
    // SAFETY: the caller's guarantees pass on.
    let (shield, _) = unsafe { admit_walk(carrier, writable) }?;
    let mut walk_ptr = carrier.cast::<ShieldValueWalk>();
    // SAFETY: the carrier is admitted aligned, writable and exclusively lent for this call.
    let state = unsafe { walk_ptr.as_mut() };
    // SAFETY: the transaction's buffers stay as init and encrypt left them.
    let (_, value) = unsafe { resolve_source(&shield, state.source, state.index) }?;
    if value.as_ptr() != state.value || value.len() != state.value_len {
        return Err(Status::InvalidArgument);
    }
    // SAFETY: as above.
    let leaf_view = unsafe { shield.signing().leaf_view() }?;
    let output = action.take(&mut state.progress, &leaf_view, value).map_err(walk::status)?;
    state.clear_tail();
    Ok(output)
}

/// Admits a Shield value cursor and advances a batch into `nodes`.
///
/// # Safety
///
/// As [`step_shield`].
unsafe fn step_shield_many(
    carrier: NonNull<u8>,
    writable: &[Extent],
    nodes: MutSlice,
) -> Result<(usize, bool), Status> {
    let carrier = carrier.cast::<ShieldTransactionValueCursor>();
    // SAFETY: the caller's guarantees pass on.
    let (shield, separated) = unsafe { admit_walk(carrier, writable) }?;
    // SAFETY: `staging` validated alignment and extent; `separated` proves exclusive access.
    let slots = unsafe { UninitCursorNode::slice_from_staging(nodes, separated) }?;
    let mut walk_ptr = carrier.cast::<ShieldValueWalk>();
    // SAFETY: the carrier is admitted aligned, writable and exclusively lent for this call.
    let state = unsafe { walk_ptr.as_mut() };
    // SAFETY: the transaction's buffers stay as init and encrypt left them.
    let (_, value) = unsafe { resolve_source(&shield, state.source, state.index) }?;
    if value.as_ptr() != state.value || value.len() != state.value_len {
        return Err(Status::InvalidArgument);
    }
    // SAFETY: as above.
    let leaf_view = unsafe { shield.signing().leaf_view() }?;
    let batch = state
        .progress
        .next_nodes(
            &leaf_view,
            value,
            |node, slot| {
                slot.replace(&node);
            },
            slots,
        )
        .map_err(walk::status)?;
    state.clear_tail();
    Ok((batch.written, batch.done))
}

/// Admits the transaction the state of a value cursor carrier holds with the writable buffers
/// of a call; any other tag is an invalid argument.
///
/// # Safety
///
/// `carrier` is aligned and readable; the transaction its state holds is null or one the init
/// export wrote.
// reason: 1 slice implementation replaces 3 const-generic copies on Cortex-M33.
#[inline(never)]
unsafe fn admit_walk(
    carrier: NonNull<ShieldTransactionValueCursor>,
    writable: &[Extent],
) -> Result<(AdmittedShield, Separated), Status> {
    // SAFETY: the carrier is admitted aligned and readable; every field of the state takes
    // every bit pattern, and no other reference to it is live.
    let state = unsafe { carrier.cast::<ShieldValueWalk>().as_ref() };
    if state.tag != VALUE_TAG {
        return Err(Status::InvalidArgument);
    }
    // SAFETY: the caller's guarantees pass on.
    unsafe { handle::admit_review_slices(NonNull::new(state.owner().cast_mut()), writable, &[]) }
}

/// The status of a type the outer proof cannot resolve: `incomplete` when the proof lacks it.
const fn query_path_status(failure: QueryError, incomplete: Status) -> Status {
    match failure {
        QueryError::UnknownType => incomplete,
        QueryError::Malformed => Status::MetadataMalformed,
    }
}
