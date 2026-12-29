//! The cursors over a Shield transaction: value cursors over its outer extension and implicit
//! values and its outer call, and type path cursors over its outer proof's types.

use core::ptr::{self, NonNull};

use bittensor_metadata::cursor::progress::Progress;
use bittensor_metadata::decode::QueryError;
use bittensor_metadata::proof::parts;
use bittensor_metadata::registry::TypeId;
use bittensor_metadata::registry::path::Path;

use crate::metadata::cursor::{self, TypePathCursor, TypePathWalk, ValueCursor};
use crate::metadata::path::{self, PathStep};
use crate::metadata::walk::{self, StepAction};
use crate::range::{Extent, Separated};
use crate::shield::handle::{self, AdmittedShield};
use crate::shield::{ShieldEncryptedTransaction, ShieldTransaction};
use crate::slice::{self, MutSlice};
use crate::status::Status;

/// Value source selector for the outer call.
const CALL: u32 = 0;

/// Value source selector for an outer extension's explicit value.
const EXTENSION: u32 = 1;

/// Value source selector for an outer extension's implicit value.
const IMPLICIT: u32 = 2;

/// Bytes after a value walk's fields, up to the alignment.
const VALUE_TAIL: usize = if size_of::<usize>() == size_of::<u64>() { 4 } else { 0 };

/// A value cursor over a Shield transaction stored inside a [`ValueCursor`] carrier.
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
    size_of::<ShieldValueWalk>()
        == 4 * size_of::<u32>() + 3 * size_of::<usize>() + size_of::<Progress>() + VALUE_TAIL
        && size_of::<ShieldValueWalk>() <= cursor::VALUE_CURSOR_BYTES
        && align_of::<ShieldValueWalk>() <= align_of::<ValueCursor>(),
    "a Shield value walk fits BtValueCursor",
);

impl ShieldValueWalk {
    /// Initializes the walk directly in `output` without staging a full walk on the stack.
    ///
    /// # Safety
    ///
    /// `output` is aligned, writable and separated from every other buffer of the call.
    unsafe fn write_start(
        output: NonNull<ValueCursor>,
        owner: *const u8,
        source: u32,
        index: u32,
        value: &[u8],
        type_id: TypeId,
    ) {
        let _: usize = owner.expose_provenance();
        // SAFETY: the caller guarantees `output` is aligned and writable for the full carrier.
        unsafe { output.write_bytes(0, 1) };
        let mut walk_ptr = output.cast::<Self>();
        // SAFETY: every byte of `output` is initialized to zero, which is valid for every field,
        // and the walk fits `ValueCursor` at its alignment (asserted).
        let walk = unsafe { walk_ptr.as_mut() };
        walk.tag = cursor::SHIELD_VALUE_TAG;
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
pub unsafe extern "C" fn bt_shield_transaction_outer_extension_value_cursor_init(
    carrier: Option<NonNull<ShieldTransaction>>,
    extension_index: usize,
    out_cursor: Option<NonNull<ValueCursor>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { extension_init(carrier, extension_index, out_cursor, EXTENSION) })
}

/// Starts a value cursor over the outer implicit value at `extension_index`.
///
/// # Safety
///
/// As [`bt_shield_transaction_outer_extension_value_cursor_init`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_shield_transaction_outer_implicit_value_cursor_init(
    carrier: Option<NonNull<ShieldTransaction>>,
    extension_index: usize,
    out_cursor: Option<NonNull<ValueCursor>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { extension_init(carrier, extension_index, out_cursor, IMPLICIT) })
}

/// Starts a value cursor over the outer call of an encrypted transaction.
///
/// # Safety
///
/// `carrier`, when not null and aligned, addresses an encrypted Shield transaction, whose
/// buffers stay; `output_cursor`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_shield_encrypted_transaction_outer_call_value_cursor_init(
    carrier: Option<NonNull<ShieldEncryptedTransaction>>,
    output_cursor: Option<NonNull<ValueCursor>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { encrypted_outer_call_value_cursor_init(carrier, output_cursor) })
}

/// [`bt_shield_encrypted_transaction_outer_call_value_cursor_init`] with `?`.
///
/// # Safety
///
/// As [`bt_shield_encrypted_transaction_outer_call_value_cursor_init`].
unsafe fn encrypted_outer_call_value_cursor_init(
    carrier: Option<NonNull<ShieldEncryptedTransaction>>,
    output_cursor: Option<NonNull<ValueCursor>>,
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
pub unsafe extern "C" fn bt_shield_transaction_outer_type_path_cursor_type_init(
    carrier: Option<NonNull<ShieldTransaction>>,
    type_id: u32,
    output_cursor: Option<NonNull<TypePathCursor>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { outer_type_path_cursor_init(carrier, type_id, output_cursor) })
}

/// [`bt_shield_transaction_outer_type_path_cursor_type_init`] with `?`.
///
/// # Safety
///
/// As [`bt_shield_transaction_outer_type_path_cursor_type_init`].
unsafe fn outer_type_path_cursor_init(
    carrier: Option<NonNull<ShieldTransaction>>,
    type_id: u32,
    output_cursor: Option<NonNull<TypePathCursor>>,
) -> Result<(), Status> {
    let output = slice::aligned(output_cursor).map_err(Status::pointer)?;
    // SAFETY: the caller guarantees a Shield transaction the init export wrote.
    let (shield, _) = unsafe {
        handle::admit_review(carrier.map(NonNull::cast), [Extent::pointee(output_cursor)], [])
    }?;
    // SAFETY: as above.
    unsafe { path_init(&shield, type_id, output) }
}

/// As [`bt_shield_transaction_outer_type_path_cursor_type_init`], over an encrypted
/// transaction.
///
/// # Safety
///
/// As [`bt_shield_encrypted_transaction_outer_call_value_cursor_init`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_shield_encrypted_transaction_outer_call_type_path_cursor_type_init(
    carrier: Option<NonNull<ShieldEncryptedTransaction>>,
    type_id: u32,
    output_cursor: Option<NonNull<TypePathCursor>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        encrypted_outer_call_type_path_cursor_init(carrier, type_id, output_cursor)
    })
}

/// [`bt_shield_encrypted_transaction_outer_call_type_path_cursor_type_init`] with `?`.
///
/// # Safety
///
/// As [`bt_shield_encrypted_transaction_outer_call_type_path_cursor_type_init`].
unsafe fn encrypted_outer_call_type_path_cursor_init(
    carrier: Option<NonNull<ShieldEncryptedTransaction>>,
    type_id: u32,
    output_cursor: Option<NonNull<TypePathCursor>>,
) -> Result<(), Status> {
    let output = slice::aligned(output_cursor).map_err(Status::pointer)?;
    // SAFETY: the caller guarantees an encrypted Shield transaction.
    let (shield, _) = unsafe {
        handle::admit_encrypted(carrier.map(NonNull::cast), [Extent::pointee(output_cursor)], [])
    }?;
    // SAFETY: as above.
    unsafe { path_init(&shield, type_id, output) }
}

/// Steps a type path walk over a Shield transaction's outer proof.
///
/// # Safety
///
/// `owner`, when not null and aligned, addresses a Shield transaction the init export wrote, whose
/// buffers stay as it left them.
// reason: stack-frame barrier keeping Shield type-path frame isolated from sibling cursor owners on Cortex-M33.
#[inline(never)]
pub(crate) unsafe fn type_path_step(
    owner: Option<NonNull<u8>>,
    state: &TypePathWalk,
    writable: &[Extent; path::STEP_WRITABLE],
) -> Result<PathStep, Status> {
    // SAFETY: the caller guarantees the walk's transaction is one the init export wrote.
    let (shield, _) = unsafe { handle::admit_review(owner, *writable, []) }?;
    // SAFETY: the signing transaction, its proof transaction and the outer values stay as
    // init left them.
    let _ = unsafe { shield.outer_bounds(shield.outer_extension_count()?) }?;
    // SAFETY: as above.
    let leaf_view = unsafe { shield.signing().leaf_view() }?;
    path::stepped_leaf(&leaf_view, state, Status::InvalidArgument, Status::MetadataMalformed)
}

/// Starts a value cursor over an outer extension or implicit value.
///
/// # Safety
///
/// As [`bt_shield_transaction_outer_extension_value_cursor_init`].
unsafe fn extension_init(
    carrier: Option<NonNull<ShieldTransaction>>,
    extension_index: usize,
    out_cursor: Option<NonNull<ValueCursor>>,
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
/// The transaction's buffers stay as init left them, and `output` is aligned, writable and
/// separated from every buffer.
unsafe fn path_init(
    shield: &AdmittedShield,
    type_id: u32,
    output: NonNull<TypePathCursor>,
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
        cursor::SHIELD_TYPE_PATH_TAG,
        TypeId::new(type_id),
    );
    // SAFETY: the caller guarantees the carrier is aligned, writable and separated.
    unsafe {
        output.write_bytes(0, 1);
    }
    // SAFETY: `TypePathCursor` holds `TypePathWalk` at alignment 8 and `output` is aligned and
    // writable.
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

/// Writes the walk at the start of the value `source` at `index` names directly into `output`.
///
/// # Safety
///
/// The transaction's buffers stay as init and encrypt left them, and `output` is aligned, writable
/// and separated from every buffer.
// reason: stack-frame barrier keeping outer_extension_at locals out of extension_init during
// admit_review_slices on Cortex-M33.
#[inline(never)]
unsafe fn write_start(
    shield: &AdmittedShield,
    source: u32,
    index: u32,
    output: NonNull<ValueCursor>,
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
/// `carrier` is aligned for [`ValueCursor`] and readable; `writable` lists every writable buffer.
// reason: stack-frame barrier keeping Shield step frame isolated from sibling cursor owners on Cortex-M33.
#[inline(never)]
pub(crate) unsafe fn step_shield(
    carrier: NonNull<ValueCursor>,
    writable: &[Extent],
    action: StepAction,
) -> Result<bool, Status> {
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
    let output = action.take_leaf(&mut state.progress, &leaf_view, value)?;
    state.clear_tail();
    Ok(output)
}

/// Admits a Shield value cursor and advances a batch into `nodes`.
///
/// # Safety
///
/// As [`step_shield`].
// reason: stack-frame barrier keeping Shield batch frame isolated from sibling cursor owners on Cortex-M33.
#[inline(never)]
pub(crate) unsafe fn step_shield_many(
    carrier: NonNull<ValueCursor>,
    writable: &[Extent],
    nodes: MutSlice,
) -> Result<(usize, bool), Status> {
    // SAFETY: the caller's guarantees pass on.
    let (shield, separated) = unsafe { admit_walk(carrier, writable) }?;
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
    // SAFETY: `nodes` is staged and `separated` proves exclusive access.
    let outcome =
        unsafe { walk::next_many_leaf(&mut state.progress, &leaf_view, value, nodes, separated) }?;
    state.clear_tail();
    Ok(outcome)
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
    carrier: NonNull<ValueCursor>,
    writable: &[Extent],
) -> Result<(AdmittedShield, Separated), Status> {
    // SAFETY: the carrier is admitted aligned and readable; every field of the state takes
    // every bit pattern, and no other reference to it is live.
    let state = unsafe { carrier.cast::<ShieldValueWalk>().as_ref() };
    if state.tag != cursor::SHIELD_VALUE_TAG {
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
