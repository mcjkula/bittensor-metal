//! The extrinsic cursor exports and the mirrors of the header's cursor and part.
//!
//! The cursor state a caller stores is integers and addresses only: the tag, the owner's
//! kind and handle, the extrinsic and the core cursor, at the start of the header's storage;
//! the rest of the storage stays zero.

use core::mem::offset_of;
use core::ptr::{self, NonNull};

use metadata::decode::QueryError;
use metadata::registry::wire::ViewError;
use metadata::value::WalkError;
use runtime::extrinsic::cursor::{self, CursorError, Part, PartKind, ProofParts};

use crate::admission;
use crate::metadata::handle::{
    self, AdmittedMetadata, AdmittedProofTransaction, Metadata, ProofTransaction,
};
use crate::metadata::{proof_transaction, query};
use crate::range::{Extent, Separated};
use crate::slice::{self, Slice};
use crate::status::Status;

/// Bytes of `BittensorMetalExtrinsicCursor`.
pub const EXTRINSIC_CURSOR_BYTES: usize = 48;

/// Alignment of `BittensorMetalExtrinsicCursor`.
const EXTRINSIC_CURSOR_ALIGNMENT: usize = 8;

/// Words of `BittensorMetalExtrinsicCursor`, for provenance-preserving storage.
pub(crate) const EXTRINSIC_CURSOR_WORDS: usize = EXTRINSIC_CURSOR_BYTES / size_of::<*const ()>();

/// The tag of a stored extrinsic cursor.
const EXTRINSIC_CURSOR_TAG: u32 = 0x4558_5443;

/// The owner of a cursor over an extrinsic a metadata handle types.
const OWNER_METADATA: u32 = 1;

/// The owner of a cursor over a proof transaction's extrinsic.
const OWNER_PROOF_TRANSACTION: u32 = 2;

/// `BITTENSOR_METAL_EXTRINSIC_PART_ADDRESS`.
pub const EXTRINSIC_PART_ADDRESS: u8 = 0;

/// `BITTENSOR_METAL_EXTRINSIC_PART_SIGNATURE`.
pub const EXTRINSIC_PART_SIGNATURE: u8 = 1;

/// `BITTENSOR_METAL_EXTRINSIC_PART_EXTENSION`.
pub const EXTRINSIC_PART_EXTENSION: u8 = 2;

/// `BITTENSOR_METAL_EXTRINSIC_PART_CALL`.
pub const EXTRINSIC_PART_CALL: u8 = 3;

/// The header's `BittensorMetalExtrinsicPart`.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct ExtrinsicPart {
    /// The part's bytes, inside the extrinsic.
    pub encoded: Slice,
    /// The extension's identifier, inside the metadata; empty for other parts.
    pub extension_identifier: Slice,
    /// The part's type.
    pub type_id: u32,
    /// One of the `EXTRINSIC_PART_*` kinds.
    pub kind: u8,
    /// The bytes up to the part's alignment, kept zero.
    pub tail: [u8; PART_TAIL],
}

/// Bytes after the kind up to the part's alignment.
const PART_TAIL: usize = 3;

const _: () = assert!(
    size_of::<ExtrinsicPart>() == 2 * size_of::<Slice>() + size_of::<u32>() + 1 + PART_TAIL
        && align_of::<ExtrinsicPart>() == align_of::<usize>(),
    "BittensorMetalExtrinsicPart layout",
);

impl ExtrinsicPart {
    /// The part an exhausted cursor reports.
    pub const ZERO: Self = Self {
        encoded: Slice { ptr: ptr::null(), len: 0 },
        extension_identifier: Slice { ptr: ptr::null(), len: 0 },
        type_id: 0,
        kind: 0,
        tail: [0; PART_TAIL],
    };
}

/// The header's `BittensorMetalExtrinsicCursor`: caller storage for one extrinsic cursor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C, align(8))]
pub struct ExtrinsicCursor {
    /// The storage, in address-sized words. The words are pointers so that a copy of the cursor
    /// keeps the addresses the state holds.
    pub storage: [*const (); EXTRINSIC_CURSOR_WORDS],
}

const _: () = assert!(
    size_of::<ExtrinsicCursor>() == EXTRINSIC_CURSOR_BYTES
        && align_of::<ExtrinsicCursor>() == EXTRINSIC_CURSOR_ALIGNMENT
        && size_of::<*const ()>() == size_of::<usize>(),
    "BittensorMetalExtrinsicCursor layout",
);

/// The state a cursor keeps in caller storage, integers and addresses only: the tag, the
/// owner's kind and handle, the extrinsic and the core cursor.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub(crate) struct ExtrinsicWalk {
    /// [`EXTRINSIC_CURSOR_TAG`].
    pub tag: u32,
    /// [`OWNER_METADATA`] or [`OWNER_PROOF_TRANSACTION`].
    pub owner_kind: u32,
    /// The owner's handle.
    pub owner: *const u8,
    /// The extrinsic.
    pub encoded: Slice,
    /// Where the walk is.
    pub cursor: cursor::ExtrinsicCursor,
}

/// Bytes of the state at the start of the storage; the rest stays zero.
pub(crate) const WALK_BYTES: usize = size_of::<ExtrinsicWalk>();

/// Words of the state.
const WALK_WORDS: usize = WALK_BYTES / size_of::<usize>();

const _: () = assert!(
    WALK_BYTES.is_multiple_of(size_of::<usize>())
        && WALK_BYTES <= EXTRINSIC_CURSOR_BYTES
        && align_of::<ExtrinsicWalk>() <= align_of::<ExtrinsicCursor>()
        && WALK_BYTES
            == 2 * size_of::<u32>()
                + size_of::<usize>()
                + size_of::<Slice>()
                + size_of::<cursor::ExtrinsicCursor>(),
    "the extrinsic cursor state fits the header storage, without padding",
);

/// Starts a cursor over the parts of `encoded`, an extrinsic the metadata types.
///
/// # Safety
///
/// `metadata`, when not null and aligned, is a handle `bittensor_metal_metadata_init` wrote,
/// whose bytes are unchanged; `encoded` lends readable bytes; `out_cursor`, when not null and
/// aligned, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_runtime_extrinsic_cursor_init(
    metadata: Option<NonNull<Metadata>>,
    encoded: Slice,
    out_cursor: Option<NonNull<ExtrinsicCursor>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { cursor_init(metadata, encoded, out_cursor) })
}

/// Reads the next part of the extrinsic, or reports through `out_has_value` that none is left.
///
/// # Safety
///
/// `cursor`, when not null and aligned, is valid for reads and writes; its owner handle and
/// extrinsic, when an init export wrote it, are unchanged; `out_part`, when not null and
/// aligned, and `out_has_value`, when not null, are valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_runtime_extrinsic_cursor_next(
    cursor: Option<NonNull<ExtrinsicCursor>>,
    out_part: Option<NonNull<ExtrinsicPart>>,
    out_has_value: Option<NonNull<u8>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { cursor_next(cursor, out_part, out_has_value) })
}

/// Starts a cursor over the parts of `encoded`, which must be the extrinsic of the verified
/// proof transaction: its values and its call.
///
/// # Safety
///
/// `transaction`, when not null and aligned, is a workspace
/// `bittensor_metal_metadata_proof_transaction_init` filled, whose borrowed bytes are unchanged;
/// `encoded` lends readable bytes; `out_cursor`, when not null and aligned, is valid for a
/// write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_runtime_proof_extrinsic_cursor_init(
    transaction: Option<NonNull<ProofTransaction>>,
    encoded: Slice,
    out_cursor: Option<NonNull<ExtrinsicCursor>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { proof_cursor_init(transaction, encoded, out_cursor) })
}

/// Starts a cursor over an extrinsic typed by a metadata handle.
///
/// # Safety
///
/// As [`bittensor_metal_runtime_extrinsic_cursor_init`].
unsafe fn cursor_init(
    metadata: Option<NonNull<Metadata>>,
    encoded: Slice,
    out_cursor: Option<NonNull<ExtrinsicCursor>>,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees a handle the init export wrote.
    let bound = unsafe { handle::admit_metadata(metadata) }?;
    let _: Option<_> = encoded.extent().range().map_err(Status::extent)?;
    let output = slice::aligned(out_cursor).map_err(Status::pointer)?;
    let writable = [Extent::pointee(out_cursor)];
    let retained = bound.retained();
    let separated = admission::separate_slices(&writable, &retained)?;
    let _: Separated = admission::check_borrowed_slices(&writable, &[encoded.extent()], separated)?;
    // SAFETY: the handle is admitted and its bytes stay as init left them.
    let opened = unsafe { bound.view() }?;
    // SAFETY: the caller guarantees the extrinsic is readable.
    let bytes = unsafe { admission::input(encoded) }?;
    let started =
        cursor::ExtrinsicCursor::new_metadata_view(&opened, bytes).map_err(cursor_status)?;
    // SAFETY: the carrier is admitted aligned and separated from every buffer.
    unsafe { publish(output, OWNER_METADATA, bound.address(), encoded, started) };
    Ok(())
}

/// Starts a cursor over a proof transaction's extrinsic.
///
/// # Safety
///
/// As [`bittensor_metal_runtime_proof_extrinsic_cursor_init`].
unsafe fn proof_cursor_init(
    transaction: Option<NonNull<ProofTransaction>>,
    encoded: Slice,
    out_cursor: Option<NonNull<ExtrinsicCursor>>,
) -> Result<(), Status> {
    let _: Option<_> = encoded.extent().range().map_err(Status::extent)?;
    let output = slice::aligned(out_cursor).map_err(Status::pointer)?;
    let writable = [Extent::pointee(out_cursor)];
    // SAFETY: the caller guarantees a workspace the init export filled.
    let (bound, _) = unsafe { proof_transaction::admitted_transaction(transaction, writable) }?;
    let _: Separated = admission::separate(writable, [encoded.extent()])?;
    // SAFETY: the handle is admitted and its buffers stay as init left them.
    let parts = unsafe { proof_parts(&bound) }?;
    // SAFETY: the caller guarantees the extrinsic is readable.
    let bytes = unsafe { admission::input(encoded) }?;
    let started = cursor::ExtrinsicCursor::new_proof_parts(&parts, bytes).map_err(cursor_status)?;
    // SAFETY: the carrier is admitted aligned and separated from every buffer.
    unsafe { publish(output, OWNER_PROOF_TRANSACTION, bound.address(), encoded, started) };
    Ok(())
}

/// Writes a zeroed cursor storage, then the state of a cursor at its start.
///
/// # Safety
///
/// `out` is aligned, valid for a write of a cursor and separated from every buffer of the call.
const unsafe fn publish(
    output: NonNull<ExtrinsicCursor>,
    owner_kind: u32,
    owner: *const u8,
    encoded: Slice,
    started: cursor::ExtrinsicCursor,
) {
    let walk =
        ExtrinsicWalk { tag: EXTRINSIC_CURSOR_TAG, owner_kind, owner, encoded, cursor: started };
    // SAFETY: the caller guarantees the write.
    unsafe { output.write(ExtrinsicCursor { storage: [ptr::null(); EXTRINSIC_CURSOR_WORDS] }) };
    // SAFETY: the state fits the storage at its start and needs no more alignment (asserted).
    unsafe { output.cast::<ExtrinsicWalk>().write(walk) };
}

/// Steps an extrinsic cursor.
///
/// # Safety
///
/// As [`bittensor_metal_runtime_extrinsic_cursor_next`].
unsafe fn cursor_next(
    cursor: Option<NonNull<ExtrinsicCursor>>,
    out_part: Option<NonNull<ExtrinsicPart>>,
    out_has_value: Option<NonNull<u8>>,
) -> Result<(), Status> {
    let carrier = slice::aligned(cursor).map_err(Status::pointer)?;
    // SAFETY: the carrier is admitted aligned and readable, and its storage takes every bit
    // pattern.
    let stored = unsafe { carrier.as_ref() };
    let state = carrier.cast::<ExtrinsicWalk>();
    // SAFETY: the state is at the start of the storage and takes every bit pattern.
    let walk = unsafe { state.as_ref() };
    if walk.tag != EXTRINSIC_CURSOR_TAG {
        return Err(Status::InvalidArgument);
    }
    let part_out = slice::aligned(out_part).map_err(Status::pointer)?;
    let has_value = admission::admitted(out_has_value)?;
    if !is_zero_tail(stored) {
        return Err(Status::InvalidArgument);
    }
    let _: Option<_> = walk.encoded.extent().range().map_err(Status::extent)?;
    match walk.owner_kind {
        // SAFETY: the caller guarantees the handle, cursor and out-parameters.
        OWNER_METADATA => unsafe { step_metadata(state, part_out, has_value) },
        // SAFETY: as above.
        OWNER_PROOF_TRANSACTION => unsafe { step_proof_transaction(state, part_out, has_value) },
        _ => Err(Status::InvalidArgument),
    }
}

/// Admits a metadata-owned extrinsic step out of line so its `[Extent; 3]` and `[Extent; 1]`
/// arrays do not remain on `step_metadata`'s stack frame during decoding.
///
/// # Safety
///
/// `state`, `part_out` and `has_value` are admitted aligned pointers; the owner handle stays as
/// init left it.
// reason: keeps 32 bytes of admission arrays out of `step_metadata` on Cortex-M33 (PR2).
#[inline(never)]
unsafe fn admit_metadata_step(
    state: NonNull<ExtrinsicWalk>,
    part_out: NonNull<ExtrinsicPart>,
    has_value: NonNull<u8>,
) -> Result<AdmittedMetadata, Status> {
    // SAFETY: the caller guarantees `state` is readable and valid for `ExtrinsicWalk`.
    let walk = unsafe { state.as_ref() };
    let writable = [
        Extent::pointee(Some(state.cast::<ExtrinsicCursor>())),
        Extent::pointee(Some(part_out)),
        Extent::pointee(Some(has_value)),
    ];
    let lent = [walk.encoded.extent()];
    let handle = NonNull::new(walk.owner.cast_mut());
    // SAFETY: the caller guarantees the handle the init export wrote.
    let (bound, _) =
        unsafe { query::admitted_metadata_slices(handle.map(NonNull::cast), &writable, &lent) }?;
    Ok(bound)
}

/// Steps an extrinsic cursor owned by a metadata handle and publishes the result in place.
///
/// # Safety
///
/// `state`, `part_out` and `has_value` are admitted aligned pointers; the owner handle and
/// extrinsic stay as their init export left them.
// reason: stack-frame barrier separating the metadata step frame from `cursor_next` and 1
// sibling proof transaction arm on Cortex-M33.
#[inline(never)]
unsafe fn step_metadata(
    mut state: NonNull<ExtrinsicWalk>,
    part_out: NonNull<ExtrinsicPart>,
    has_value: NonNull<u8>,
) -> Result<(), Status> {
    // SAFETY: the caller's guarantees pass on unchanged.
    let bound = unsafe { admit_metadata_step(state, part_out, has_value) }?;
    // SAFETY: the caller guarantees `state` is readable and valid for `ExtrinsicWalk`.
    let walk = unsafe { state.as_ref() };
    // SAFETY: the extrinsic's extent is admitted, and the caller lends it unchanged.
    let encoded = unsafe { admission::input(walk.encoded) }?;
    // SAFETY: the handle is admitted and its bytes stay as init left them.
    let opened = unsafe { bound.view() }?;
    let mut advanced = walk.cursor;
    let found = advanced.next_metadata_view(&opened, encoded).map_err(cursor_status)?;
    // SAFETY: the out-parameter is admitted, aligned and separated from every buffer.
    let flag = unsafe { write_part(part_out, found.as_ref()) };
    // SAFETY: the carrier is admitted aligned, writable and separated from every buffer.
    unsafe { state.as_mut() }.cursor = advanced;
    // SAFETY: the out-parameter is admitted and separated from every buffer.
    unsafe { admission::put(has_value, flag) };
    Ok(())
}

/// Admits a proof-transaction-owned extrinsic step out of line so its `[Extent; 3]` and
/// `[Extent; 1]` arrays do not remain on `step_proof_transaction`'s stack frame during decoding.
///
/// # Safety
///
/// `state`, `part_out` and `has_value` are admitted aligned pointers; the owner handle stays as
/// init left it.
// reason: keeps 32 bytes of admission arrays out of `step_proof_transaction` on Cortex-M33 (PR2).
#[inline(never)]
unsafe fn admit_proof_step(
    state: NonNull<ExtrinsicWalk>,
    part_out: NonNull<ExtrinsicPart>,
    has_value: NonNull<u8>,
) -> Result<AdmittedProofTransaction, Status> {
    // SAFETY: the caller guarantees `state` is readable and valid for `ExtrinsicWalk`.
    let walk = unsafe { state.as_ref() };
    let writable = [
        Extent::pointee(Some(state.cast::<ExtrinsicCursor>())),
        Extent::pointee(Some(part_out)),
        Extent::pointee(Some(has_value)),
    ];
    let lent = [walk.encoded.extent()];
    let handle = NonNull::new(walk.owner.cast_mut());
    // SAFETY: the caller guarantees the workspace the init export filled.
    let (bound, separated) = unsafe {
        proof_transaction::admitted_transaction_slices(handle.map(NonNull::cast), &writable)
    }?;
    let _: Separated = admission::check_borrowed_slices(&writable, &lent, separated)?;
    Ok(bound)
}

/// Steps an extrinsic cursor owned by a proof transaction handle and publishes the result in place.
///
/// # Safety
///
/// As [`step_metadata`], with a proof transaction owner handle.
// reason: stack-frame barrier separating the proof transaction step frame from 1 sibling
// metadata arm inside bittensor_metal_runtime_extrinsic_cursor_next on Cortex-M33.
#[inline(never)]
unsafe fn step_proof_transaction(
    mut state: NonNull<ExtrinsicWalk>,
    part_out: NonNull<ExtrinsicPart>,
    has_value: NonNull<u8>,
) -> Result<(), Status> {
    // SAFETY: the caller's guarantees pass on unchanged.
    let bound = unsafe { admit_proof_step(state, part_out, has_value) }?;
    // SAFETY: the caller guarantees `state` is readable and valid for `ExtrinsicWalk`.
    let walk = unsafe { state.as_ref() };
    // SAFETY: the extrinsic's extent is admitted, and the caller lends it unchanged.
    let encoded = unsafe { admission::input(walk.encoded) }?;
    // SAFETY: the handle is admitted and its buffers stay as init left them.
    let parts = unsafe { proof_parts(&bound) }?;
    let mut advanced = walk.cursor;
    let found = advanced.next_proof_parts(&parts, encoded).map_err(cursor_status)?;
    // SAFETY: the out-parameter is admitted, aligned and separated from every buffer.
    let flag = unsafe { write_part(part_out, found.as_ref()) };
    // SAFETY: the carrier is admitted aligned, writable and separated from every buffer.
    unsafe { state.as_mut() }.cursor = advanced;
    // SAFETY: the out-parameter is admitted and separated from every buffer.
    unsafe { admission::put(has_value, flag) };
    Ok(())
}

/// Writes `found`, or the zeroed part when absent, directly into `part_out` without staging an
/// `ExtrinsicPart` on the caller's stack, and returns [`TRUE`] or [`FALSE`].
///
/// # Safety
///
/// `part_out` is aligned, writable and separated from every buffer `found` borrows.
unsafe fn write_part(part_out: NonNull<ExtrinsicPart>, found: Option<&Part<'_>>) -> u8 {
    let Some(part) = found else {
        // SAFETY: the caller guarantees `part_out` is aligned and writable for `ExtrinsicPart`.
        unsafe { part_out.write_bytes(0, 1) };
        return crate::runtime::FALSE;
    };
    let (kind, extension_identifier) = match part.kind {
        PartKind::Address => (EXTRINSIC_PART_ADDRESS, ExtrinsicPart::ZERO.extension_identifier),
        PartKind::Signature => (EXTRINSIC_PART_SIGNATURE, ExtrinsicPart::ZERO.extension_identifier),
        PartKind::Extension(identifier) => {
            (EXTRINSIC_PART_EXTENSION, crate::runtime::lent_bytes(identifier))
        }
        PartKind::Call => (EXTRINSIC_PART_CALL, ExtrinsicPart::ZERO.extension_identifier),
    };
    let base = part_out.as_ptr().cast::<u8>();
    // SAFETY: `part_out` is writable for `ExtrinsicPart`; each field offset lies inside it.
    unsafe {
        base.wrapping_add(offset_of!(ExtrinsicPart, encoded))
            .cast::<Slice>()
            .write_unaligned(crate::runtime::lent_bytes(part.encoded));
    }
    // SAFETY: as above.
    unsafe {
        base.wrapping_add(offset_of!(ExtrinsicPart, extension_identifier))
            .cast::<Slice>()
            .write_unaligned(extension_identifier);
    }
    // SAFETY: as above.
    unsafe {
        base.wrapping_add(offset_of!(ExtrinsicPart, type_id))
            .cast::<u32>()
            .write_unaligned(part.type_id.get());
    }
    // SAFETY: as above.
    unsafe { base.wrapping_add(offset_of!(ExtrinsicPart, kind)).write(kind) };
    // SAFETY: as above.
    unsafe {
        base.wrapping_add(offset_of!(ExtrinsicPart, tail))
            .cast::<[u8; PART_TAIL]>()
            .write_unaligned(ExtrinsicPart::ZERO.tail);
    }
    crate::runtime::TRUE
}

/// Builds compact [`ProofParts`] from an admitted proof transaction without reopening
/// [`Transaction`](metadata::proof::transaction::Transaction).
///
/// # Safety
///
/// The handle's proof, call, extension, implicit and workspace buffers stay as init left them.
unsafe fn proof_parts(bound: &AdmittedProofTransaction) -> Result<ProofParts<'_, '_>, Status> {
    // SAFETY: the caller guarantees every buffer stays readable and unchanged.
    let proof = unsafe { admission::input(bound.proof()) }?;
    // SAFETY: as for the proof.
    let call = unsafe { admission::input(bound.call()) }?;
    // SAFETY: as for the proof.
    let extension = unsafe { admission::input(bound.extension()) }?;
    // SAFETY: as for the proof.
    let implicit = unsafe { admission::input(bound.implicit()) }?;
    // SAFETY: as for the proof.
    let workspace = unsafe { bound.proof_workspace_bytes() }?;
    Ok(ProofParts { proof, call, extension, implicit, workspace, verified: bound.verified() })
}

/// Whether the reserved storage words after the state are zero.
fn is_zero_tail(stored: &ExtrinsicCursor) -> bool {
    stored.storage.iter().skip(WALK_WORDS).all(|word| word.is_null())
}

/// The header part of a part the cursor reads.
pub const fn extrinsic_part(part: &Part<'_>) -> ExtrinsicPart {
    let (kind, extension_identifier) = match part.kind {
        PartKind::Address => (EXTRINSIC_PART_ADDRESS, ExtrinsicPart::ZERO.extension_identifier),
        PartKind::Signature => (EXTRINSIC_PART_SIGNATURE, ExtrinsicPart::ZERO.extension_identifier),
        PartKind::Extension(identifier) => {
            (EXTRINSIC_PART_EXTENSION, crate::runtime::lent_bytes(identifier))
        }
        PartKind::Call => (EXTRINSIC_PART_CALL, ExtrinsicPart::ZERO.extension_identifier),
    };
    ExtrinsicPart {
        encoded: crate::runtime::lent_bytes(part.encoded),
        extension_identifier,
        type_id: part.type_id.get(),
        kind,
        tail: ExtrinsicPart::ZERO.tail,
    }
}

/// The status of a cursor that does not step.
pub const fn cursor_status(failure: CursorError) -> Status {
    match failure {
        CursorError::InvalidCursor => Status::InvalidArgument,
        CursorError::UnsupportedExtrinsicVersion => Status::RuntimeUnsupportedExtrinsicVersion,
        CursorError::InvalidHeader(QueryError::UnknownType)
        | CursorError::InvalidValue(WalkError::UnknownType) => Status::RuntimeUnknownType,
        CursorError::InvalidValue(WalkError::NestingTooDeep) => Status::RuntimeNestingTooDeep,
        CursorError::MalformedExtrinsic
        | CursorError::InvalidHeader(QueryError::Malformed)
        | CursorError::InvalidExtension(ViewError::Malformed)
        | CursorError::InvalidProofExtension(_)
        | CursorError::InvalidValue(WalkError::Malformed | WalkError::InvalidField) => {
            Status::RuntimeDecodeMalformed
        }
    }
}
