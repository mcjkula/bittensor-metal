//! The call preimage exports: a cursor over the relations of a signing transaction, each
//! relation's view, and value and type path cursors over a relation's containing call and its
//! preimage.
//!
//! A cursor, a relation and a type path cursor hold the signing transaction's address and
//! integers; a value cursor holds the relation, the bytes it walks and its progress. Each call
//! admits the signing transaction again and checks the state against it.

use core::mem::offset_of;
use core::ptr::{self, NonNull};

use metadata::cursor::CursorError;
use metadata::cursor::path::PathCursor;
use metadata::cursor::progress::Progress;
use metadata::decode::QueryError;
use metadata::registry::TypeId;
use metadata::registry::path::Path;
use subtensor::call_preimage::{self, Relation};

use crate::admission;
use crate::metadata::node::{CursorNode, CursorNodeMutSlice};
use crate::range::{Extent, Separated, SingleCheck};
use crate::slice::{self, Slice};
use crate::status::Status;
use crate::subtensor::signing_transaction::{self, AdmittedSigning, SigningTransaction};

mod value;

/// Bytes of `BittensorMetalSubtensorCallPreimageCursor` and of
/// `BittensorMetalSubtensorCallPreimageRelation`.
pub const CALL_PREIMAGE_CURSOR_BYTES: usize = 16;

/// Bytes of `BittensorMetalSubtensorCallPreimageValueCursor`.
pub const CALL_PREIMAGE_VALUE_CURSOR_BYTES: usize = 600;

/// Bytes of `BittensorMetalSubtensorCallPreimageTypePathCursor`.
pub const CALL_PREIMAGE_TYPE_PATH_CURSOR_BYTES: usize = 24;

/// Alignment of every call preimage cursor carrier.
const CURSOR_ALIGNMENT: usize = 8;

/// The tag of a relation cursor.
const CURSOR_TAG: u32 = 0x4350_4354;

/// The tag of a relation.
const RELATION_TAG: u32 = 0x4350_524C;

/// The tag of a value cursor over a relation's call.
const VALUE_TAG: u32 = 0x4856_4354;

/// The tag of a type path cursor over a relation's call.
const TYPE_PATH_TAG: u32 = 0x4854_5043;

/// The source of a relation's containing call.
const CONTAINING_CALL: u32 = 0;

/// The source of a relation's preimage.
const PREIMAGE_CALL: u32 = 1;

/// The highest relation index a type path cursor holds; its top bit names the source.
const MAX_RELATION_INDEX: u32 = 0x7FFF_FFFF;

/// The bit of a type path cursor's relation word that names the source.
const SOURCE_SHIFT: u32 = 31;

/// Zero bytes after a relation state's tag up to the carrier's size.
const RELATION_RESERVED: usize = CALL_PREIMAGE_CURSOR_BYTES - size_of::<usize>() - 8;

/// Bytes after a value walk's last field up to its alignment on a 64-bit target, kept zero.
const VALUE_TAIL: usize = if size_of::<usize>() == size_of::<u64>() { 4 } else { 0 };

/// Words of a relation cursor or relation carrier.
const CURSOR_WORDS: usize = CALL_PREIMAGE_CURSOR_BYTES / size_of::<*const ()>();

/// Words of a value cursor carrier.
const VALUE_CURSOR_WORDS: usize = CALL_PREIMAGE_VALUE_CURSOR_BYTES / size_of::<*const ()>();

/// Words of a type path cursor carrier.
const TYPE_PATH_CURSOR_WORDS: usize = CALL_PREIMAGE_TYPE_PATH_CURSOR_BYTES / size_of::<*const ()>();

/// The header's `BittensorMetalSubtensorCallPreimageCursor`: caller storage for one walk of a
/// transaction's relations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C, align(8))]
pub struct CallPreimageCursor {
    /// The storage, in words that keep the provenance of the address they hold.
    storage: [*const (); CURSOR_WORDS],
}

/// The header's `BittensorMetalSubtensorCallPreimageRelation`: a copyable relation of a
/// signing transaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C, align(8))]
pub struct CallPreimageRelation {
    /// The storage, in words that keep the provenance of the address they hold.
    storage: [*const (); CURSOR_WORDS],
}

/// The header's `BittensorMetalSubtensorCallPreimageView`.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct CallPreimageView {
    /// The call that names the hash.
    pub containing_call: Slice,
    /// The call hash.
    pub call_hash: [u8; call_preimage::CALL_HASH_BYTES],
    /// Whether a preimage hashes to it.
    pub has_preimage: u8,
    /// The caller's bytes, which no call writes.
    pub tail: [u8; VIEW_TAIL],
}

/// Bytes after a view's flag up to its alignment.
const VIEW_TAIL: usize = size_of::<usize>() - size_of::<u8>();

/// The header's `BittensorMetalSubtensorCallPreimageValueCursor`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C, align(8))]
pub struct CallPreimageValueCursor {
    /// The storage, in words that keep the provenance of the addresses they hold.
    storage: [*const (); VALUE_CURSOR_WORDS],
}

/// The header's `BittensorMetalSubtensorCallPreimageTypePathCursor`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C, align(8))]
pub struct CallPreimageTypePathCursor {
    /// The storage, in words that keep the provenance of the address they hold.
    storage: [*const (); TYPE_PATH_CURSOR_WORDS],
}

const _: () = assert!(
    size_of::<CallPreimageCursor>() == CALL_PREIMAGE_CURSOR_BYTES
        && align_of::<CallPreimageCursor>() == CURSOR_ALIGNMENT
        && size_of::<CallPreimageRelation>() == CALL_PREIMAGE_CURSOR_BYTES
        && align_of::<CallPreimageRelation>() == CURSOR_ALIGNMENT
        && size_of::<CallPreimageView>()
            == size_of::<Slice>() + call_preimage::CALL_HASH_BYTES + size_of::<usize>()
        && size_of::<CallPreimageValueCursor>() == CALL_PREIMAGE_VALUE_CURSOR_BYTES
        && align_of::<CallPreimageValueCursor>() == CURSOR_ALIGNMENT
        && size_of::<CallPreimageTypePathCursor>() == CALL_PREIMAGE_TYPE_PATH_CURSOR_BYTES
        && align_of::<CallPreimageTypePathCursor>() == CURSOR_ALIGNMENT,
    "the call preimage carriers have the header's layout",
);

/// The reference stored in a relation cursor or relation carrier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
struct RelationReference {
    /// The signing transaction.
    transaction: *const u8,
    /// The next relation of a cursor, or the relation.
    index: u32,
    /// [`CURSOR_TAG`] or [`RELATION_TAG`].
    tag: u32,
    /// Zero.
    reserved: [u8; RELATION_RESERVED],
}

const _: () = assert!(
    size_of::<RelationReference>() == CALL_PREIMAGE_CURSOR_BYTES
        && align_of::<RelationReference>() <= align_of::<CallPreimageCursor>(),
    "a relation state fills its carrier",
);

/// A value cursor over a relation's containing call or preimage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
struct PreimageValueWalk {
    /// Names this state.
    tag: u32,
    /// Zero.
    reserved: u32,
    /// The signing transaction.
    transaction: *const u8,
    /// The relation.
    index: u32,
    /// [`CONTAINING_CALL`] or [`PREIMAGE_CALL`].
    source: u32,
    /// The first byte of the call it walks.
    call: *const u8,
    /// Bytes of the call.
    call_len: usize,
    /// Where the walk is.
    progress: Progress,
    /// The bytes up to the alignment, kept zero.
    tail: [u8; VALUE_TAIL],
}

const _: () = assert!(
    size_of::<PreimageValueWalk>()
        == 4 * size_of::<u32>() + 3 * size_of::<usize>() + size_of::<Progress>() + VALUE_TAIL
        && size_of::<PreimageValueWalk>() <= CALL_PREIMAGE_VALUE_CURSOR_BYTES
        && align_of::<PreimageValueWalk>() <= align_of::<CallPreimageValueCursor>(),
    "a preimage value cursor fits BittensorMetalSubtensorCallPreimageValueCursor",
);

/// A type path walk over a relation's containing call or preimage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
struct PreimageTypePathWalk {
    /// The signing transaction.
    transaction: *const u8,
    /// Names this state.
    tag: u32,
    /// The type whose path it walks.
    type_id: u32,
    /// The next segment.
    index: u32,
    /// The relation in the low 31 bits, the source in the top bit.
    relation_and_source: u32,
}

const _: () = assert!(
    size_of::<PreimageTypePathWalk>() == size_of::<usize>() + 4 * size_of::<u32>()
        && size_of::<PreimageTypePathWalk>() <= CALL_PREIMAGE_TYPE_PATH_CURSOR_BYTES
        && align_of::<PreimageTypePathWalk>() <= align_of::<CallPreimageTypePathCursor>(),
    "a preimage type path walk fits BittensorMetalSubtensorCallPreimageTypePathCursor",
);

/// A relation a call has admitted with its signing transaction.
#[derive(Debug)]
struct AdmittedRelation {
    /// The signing transaction.
    signing: AdmittedSigning,
    /// The relation.
    relation: Relation,
}

impl RelationReference {
    /// The state of `tag` over the signing transaction at `transaction` at `index`.
    fn new(transaction: *const u8, index: u32, tag: u32) -> Self {
        let _: usize = transaction.expose_provenance();
        Self { transaction, index, tag, reserved: [0; RELATION_RESERVED] }
    }

    /// Returns the address of the signing transaction. The caller stores it, so it takes the
    /// provenance exposed there: a forged address reaches the handle checks.
    fn transaction(&self) -> Option<NonNull<u8>> {
        NonNull::new(ptr::with_exposed_provenance_mut(self.transaction.addr()))
    }
}

impl PreimageValueWalk {
    /// Initializes the walk directly in `out` without staging a full walk on the stack.
    ///
    /// # Safety
    ///
    /// `out` is aligned, writable and separated from every other buffer of the call.
    unsafe fn write_start(
        output: NonNull<CallPreimageValueCursor>,
        relation: &RelationReference,
        source: u32,
        call: &[u8],
        type_id: TypeId,
    ) {
        // SAFETY: the caller guarantees `out` is aligned and writable for the full carrier.
        unsafe { output.write_bytes(0, 1) };
        let mut walk_ptr = output.cast::<Self>();
        // SAFETY: every byte of `out` is initialized to zero, which is valid for every field,
        // and the walk fits `CallPreimageValueCursor` at its alignment (asserted).
        let walk = unsafe { walk_ptr.as_mut() };
        walk.tag = VALUE_TAG;
        walk.transaction = relation.transaction;
        walk.index = relation.index;
        walk.source = source;
        walk.call = call.as_ptr();
        walk.call_len = call.len();
        walk.progress.write_root_zeroed(type_id);
    }

    /// Returns the relation the walk is over.
    const fn relation(&self) -> RelationReference {
        RelationReference {
            transaction: self.transaction,
            index: self.index,
            tag: RELATION_TAG,
            reserved: [0; RELATION_RESERVED],
        }
    }

    /// Zeros the reserved tail after a successful step.
    const fn clear_tail(&mut self) {
        self.tail = [0; VALUE_TAIL];
    }
}

/// Starts `out_cursor` at the first call preimage relation of `transaction`.
///
/// # Safety
///
/// `transaction`, when not null and aligned, addresses a signing transaction the init export
/// wrote, whose buffers are unchanged; `out_cursor`, when not null and aligned, is valid for a
/// write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_signing_transaction_call_preimage_cursor_init(
    transaction: Option<NonNull<SigningTransaction>>,
    out_cursor: Option<NonNull<CallPreimageCursor>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { cursor_init(transaction, out_cursor) })
}

/// Writes the next relation of `cursor` to `out_relation`, and whether there was one to
/// `out_has_value`.
///
/// # Safety
///
/// `cursor`, when not null and aligned, is a cursor the init export wrote, whose signing
/// transaction is unchanged; `out_relation`, when not null and aligned, and `out_has_value`, when
/// not null, are valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_call_preimage_cursor_next(
    cursor: Option<NonNull<CallPreimageCursor>>,
    out_relation: Option<NonNull<CallPreimageRelation>>,
    out_has_value: Option<NonNull<u8>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { cursor_next(cursor, out_relation, out_has_value) })
}

/// Writes the containing call, the call hash and whether a preimage hashes to it of `relation`
/// to `out_view`.
///
/// # Safety
///
/// `relation`, when not null and aligned, is a relation the cursor wrote, whose signing
/// transaction is unchanged; `out_view`, when not null and aligned, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_call_preimage_relation_view(
    relation: Option<NonNull<CallPreimageRelation>>,
    out_view: Option<NonNull<CallPreimageView>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { relation_view(relation, out_view) })
}

/// Starts `out_cursor` over the call of `relation` that holds its call hash.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_call_preimage_relation_view`]; `out_cursor`, when not null
/// and aligned, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_call_preimage_relation_containing_call_value_cursor_init(
    relation: Option<NonNull<CallPreimageRelation>>,
    out_cursor: Option<NonNull<CallPreimageValueCursor>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { value::cursor_init(relation, out_cursor, CONTAINING_CALL) })
}

/// Starts `out_cursor` over the preimage of `relation`; a relation without one is an invalid
/// argument.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_call_preimage_relation_containing_call_value_cursor_init`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_call_preimage_relation_preimage_call_value_cursor_init(
    relation: Option<NonNull<CallPreimageRelation>>,
    out_cursor: Option<NonNull<CallPreimageValueCursor>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { value::cursor_init(relation, out_cursor, PREIMAGE_CALL) })
}

/// Starts `out_cursor` at the first segment of the path of `type_id` in the proof of the
/// containing call of `relation`.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_call_preimage_relation_view`]; `out_cursor`, when not null
/// and aligned, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_call_preimage_relation_containing_call_type_path_cursor_type_init(
    relation: Option<NonNull<CallPreimageRelation>>,
    type_id: u32,
    out_cursor: Option<NonNull<CallPreimageTypePathCursor>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { type_path_init(relation, type_id, out_cursor, CONTAINING_CALL) })
}

/// Starts `out_cursor` at the first segment of the path of `type_id` in the proof of the
/// preimage of `relation`.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_call_preimage_relation_containing_call_type_path_cursor_type_init`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_call_preimage_relation_preimage_call_type_path_cursor_type_init(
    relation: Option<NonNull<CallPreimageRelation>>,
    type_id: u32,
    out_cursor: Option<NonNull<CallPreimageTypePathCursor>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { type_path_init(relation, type_id, out_cursor, PREIMAGE_CALL) })
}

/// Writes the next node of `cursor` to `out_node`, and whether there was one to
/// `out_has_value`.
///
/// # Safety
///
/// `cursor`, when not null and aligned, is a cursor an init export wrote, whose signing
/// transaction is unchanged; the out-parameters, when not null, are valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_call_preimage_value_cursor_next(
    cursor: Option<NonNull<CallPreimageValueCursor>>,
    out_node: Option<NonNull<CursorNode>>,
    out_has_value: Option<NonNull<u8>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { value::next(cursor, out_node, out_has_value) })
}

/// Writes up to `scratch_nodes.len` next nodes of `cursor` to `scratch_nodes`, how many to
/// `out_written`, and whether the call is complete to `out_done`.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_call_preimage_value_cursor_next`]; `scratch_nodes`, when not
/// empty, describes writable nodes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_call_preimage_value_cursor_next_many(
    cursor: Option<NonNull<CallPreimageValueCursor>>,
    scratch_nodes: CursorNodeMutSlice,
    out_written: Option<NonNull<usize>>,
    out_done: Option<NonNull<u8>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { value::next_many(cursor, scratch_nodes, out_written, out_done) })
}

/// Skips the children of the last node of `cursor`, and writes whether it had any to
/// `out_skipped`.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_call_preimage_value_cursor_next`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_call_preimage_value_cursor_skip(
    cursor: Option<NonNull<CallPreimageValueCursor>>,
    out_skipped: Option<NonNull<u8>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { value::skip(cursor, out_skipped) })
}

/// Writes the next segment of `cursor` to `out_segment`, and whether there was one to
/// `out_has_value`.
///
/// # Safety
///
/// `cursor`, when not null and aligned, is a cursor a type path init export wrote, whose signing
/// transaction is unchanged; `out_segment`, when not null and aligned, and `out_has_value`, when
/// not null, are valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_call_preimage_type_path_cursor_next(
    cursor: Option<NonNull<CallPreimageTypePathCursor>>,
    out_segment: Option<NonNull<Slice>>,
    out_has_value: Option<NonNull<u8>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { type_path_next(cursor, out_segment, out_has_value) })
}

/// Starts a relation cursor.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_signing_transaction_call_preimage_cursor_init`].
unsafe fn cursor_init(
    transaction: Option<NonNull<SigningTransaction>>,
    out_cursor: Option<NonNull<CallPreimageCursor>>,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees a signing transaction the init export wrote.
    let (admitted_signing, _) = unsafe {
        signing_transaction::admit_signing(transaction, [Extent::pointee(out_cursor)], [])
    }?;
    let output = slice::aligned(out_cursor).map_err(Status::pointer)?;
    let state = RelationReference::new(admitted_signing.address().as_ptr(), 0, CURSOR_TAG);
    // SAFETY: `aligned` checked the carrier's alignment, which the state's does not exceed, and
    // its extent, which the state fills; the caller guarantees it is writable.
    unsafe { output.cast::<RelationReference>().write(state) };
    Ok(())
}

/// Steps a relation cursor.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_call_preimage_cursor_next`].
unsafe fn cursor_next(
    cursor: Option<NonNull<CallPreimageCursor>>,
    out_relation: Option<NonNull<CallPreimageRelation>>,
    out_has_value: Option<NonNull<u8>>,
) -> Result<(), Status> {
    let carrier = slice::aligned(cursor).map_err(Status::pointer)?;
    // SAFETY: the carrier is admitted aligned and readable; every field of the state takes
    // every bit pattern.
    let state = unsafe { carrier.cast::<RelationReference>().read() };
    if state.tag != CURSOR_TAG {
        return Err(Status::InvalidArgument);
    }
    // SAFETY: the caller guarantees the cursor's signing transaction is one the init export
    // wrote, when not null.
    let owner = unsafe { signing_transaction::locate(state.transaction()) }?;
    let index = signing_transaction::u32_to_usize(state.index);
    if index > owner.relation_count() {
        return Err(Status::InvalidArgument);
    }
    let writable =
        [Extent::pointee(cursor), Extent::pointee(out_relation), Extent::pointee(out_has_value)];
    let separated = admission::validate_writable(&writable)?;
    // SAFETY: as above.
    let _: Separated = unsafe { owner.separate_from_slices(&writable, Some(separated)) }?;
    let relation_out = slice::aligned(out_relation).map_err(Status::pointer)?;
    let has_value = admission::admitted(out_has_value)?;
    if index == owner.relation_count() {
        // SAFETY: the out-parameter is admitted and separated from every buffer.
        unsafe { admission::put(has_value, crate::runtime::FALSE) };
        return Ok(());
    }
    let after = state.index.checked_add(1).ok_or(Status::InvalidArgument)?;
    let relation = RelationReference::new(owner.address().as_ptr(), state.index, RELATION_TAG);
    // SAFETY: the out-parameter is admitted aligned for a relation and separated from every
    // buffer; the state fills it.
    unsafe { relation_out.cast::<RelationReference>().write(relation) };
    // SAFETY: as above.
    unsafe { admission::put(has_value, crate::runtime::TRUE) };
    let advanced = RelationReference {
        transaction: state.transaction,
        index: after,
        tag: state.tag,
        reserved: state.reserved,
    };
    // SAFETY: the carrier is admitted aligned, separated from every buffer and writable.
    unsafe { carrier.cast::<RelationReference>().write(advanced) };
    Ok(())
}

/// Writes a relation's view.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_call_preimage_relation_view`].
unsafe fn relation_view(
    relation: Option<NonNull<CallPreimageRelation>>,
    out_view: Option<NonNull<CallPreimageView>>,
) -> Result<(), Status> {
    let carrier = slice::aligned(relation).map_err(Status::pointer)?;
    // SAFETY: the caller guarantees a relation the cursor wrote.
    let admitted_relation = unsafe {
        admit_relation(carrier, [Extent::pointee(out_view)], [Extent::pointee(relation)])
    }?;
    let output = slice::aligned(out_view).map_err(Status::pointer)?;
    // SAFETY: the signing transaction is admitted and its buffers stay as init left them.
    let call = unsafe { admission::input(admitted_relation.signing.call()) }?;
    let found = &admitted_relation.relation;
    let containing = found.containing_call(call).map_err(|_unreadable| Status::InvalidArgument)?;
    let call_hash = found.call_hash(call).map_err(|_unreadable| Status::InvalidArgument)?;
    let containing_call = Slice { ptr: containing.as_ptr(), len: containing.len() };
    let has_preimage =
        if found.preimage_index.is_some() { crate::runtime::TRUE } else { crate::runtime::FALSE };
    let call_at = output.as_ptr().wrapping_byte_add(offset_of!(CallPreimageView, containing_call));
    let hash_at = output.as_ptr().wrapping_byte_add(offset_of!(CallPreimageView, call_hash));
    let flag_at = output.as_ptr().wrapping_byte_add(offset_of!(CallPreimageView, has_preimage));
    // SAFETY: the out-parameter is admitted aligned and separated from every buffer; each field
    // lies inside it at its offset. Trailing padding keeps what the caller left there.
    unsafe { call_at.cast::<Slice>().write(containing_call) };
    // SAFETY: as above; `out` is separated from `call`.
    unsafe {
        ptr::copy_nonoverlapping(
            call_hash.as_ptr(),
            hash_at.cast::<u8>(),
            call_preimage::CALL_HASH_BYTES,
        );
    }
    // SAFETY: as above.
    unsafe { flag_at.cast::<u8>().write(has_preimage) };
    Ok(())
}

/// Starts a type path cursor over a relation's call.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_call_preimage_relation_containing_call_type_path_cursor_type_init`].
unsafe fn type_path_init(
    relation: Option<NonNull<CallPreimageRelation>>,
    type_id: u32,
    out_cursor: Option<NonNull<CallPreimageTypePathCursor>>,
    source: u32,
) -> Result<(), Status> {
    let carrier = slice::aligned(relation).map_err(Status::pointer)?;
    // SAFETY: the carrier is aligned and readable; every field takes every bit pattern.
    let state = unsafe { carrier.cast::<RelationReference>().read() };
    let writable = [Extent::pointee(out_cursor)];
    let borrowed = [Extent::pointee(relation)];
    // SAFETY: the caller guarantees a relation the cursor wrote.
    let (signing, index, _) = unsafe { admit_state_owner(state, &writable, &borrowed) }?;
    let type_id_val = TypeId::new(type_id);
    if source == CONTAINING_CALL {
        // SAFETY: the signing transaction is admitted and its buffers stay as init left them.
        let leaf_view = unsafe { signing.leaf_view() }?;
        let _: Path<'_> = leaf_view.path(type_id_val).map_err(path_status)?;
    } else {
        let found = signing.relation(index)?;
        // SAFETY: the signing transaction is admitted and its buffers stay as init left them.
        let bound =
            unsafe { signing.preimage(&found) }.map_err(|_unreadable| Status::InvalidArgument)?;
        // SAFETY: as above.
        let leaf_view = unsafe { bound.leaf_view() }?;
        let _: Path<'_> = leaf_view.path(type_id_val).map_err(path_status)?;
    }
    let output = slice::aligned(out_cursor).map_err(Status::pointer)?;
    let word = relation_word(index, source)?;
    let transaction = signing.address().as_ptr().cast_const();
    let _: usize = transaction.expose_provenance();
    let walk = PreimageTypePathWalk {
        transaction,
        tag: TYPE_PATH_TAG,
        type_id,
        index: 0,
        relation_and_source: word,
    };
    // SAFETY: `aligned` checked the carrier's alignment and extent; the caller guarantees it is
    // writable and separated from every buffer.
    unsafe {
        output.write_bytes(0, 1);
    }
    // SAFETY: `CallPreimageTypePathCursor` holds `PreimageTypePathWalk` at alignment 8 and `out`
    // is aligned and writable.
    unsafe {
        output.cast::<PreimageTypePathWalk>().write(walk);
    }
    Ok(())
}

/// The word a type path cursor holds for the relation at `index` and `source`: the index in the
/// low 31 bits and the source in the top bit.
fn relation_word(index: usize, source: u32) -> Result<u32, Status> {
    let index = u32::try_from(index).map_err(|_overflow| Status::InvalidArgument)?;
    if index > MAX_RELATION_INDEX {
        return Err(Status::InvalidArgument);
    }
    Ok(index | (source << SOURCE_SHIFT))
}

/// Steps a type path cursor.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_call_preimage_type_path_cursor_next`].
unsafe fn type_path_next(
    cursor: Option<NonNull<CallPreimageTypePathCursor>>,
    out_segment: Option<NonNull<Slice>>,
    out_has_value: Option<NonNull<u8>>,
) -> Result<(), Status> {
    let carrier = slice::aligned(cursor).map_err(Status::pointer)?;
    // SAFETY: the carrier is admitted aligned and readable; every field of the walk takes every
    // bit pattern.
    let state = unsafe { carrier.cast::<PreimageTypePathWalk>().read() };
    let segment_out = slice::aligned(out_segment).map_err(Status::pointer)?;
    let has_value = admission::admitted(out_has_value)?;
    if state.tag != TYPE_PATH_TAG {
        return Err(Status::InvalidArgument);
    }
    let writable =
        [Extent::pointee(cursor), Extent::pointee(out_segment), Extent::pointee(out_has_value)];
    let owner = NonNull::new(ptr::with_exposed_provenance_mut::<u8>(state.transaction.addr()));
    // SAFETY: the caller guarantees the walk's signing transaction is one the init export
    // wrote, when not null.
    let (signing, _) =
        unsafe { signing_transaction::admit_signing(owner.map(NonNull::cast), writable, []) }?;
    let index = signing_transaction::u32_to_usize(state.relation_and_source & MAX_RELATION_INDEX);
    let source = state.relation_and_source >> SOURCE_SHIFT;
    let relation = signing.relation(index)?;
    let admitted_relation = AdmittedRelation { signing, relation };
    let type_id = TypeId::new(state.type_id);
    // SAFETY: the signing transaction is admitted and its buffers stay as init left them.
    let step = unsafe { stepped(&admitted_relation, source, type_id, state.index) }?;
    let (published, flag) = match step.0 {
        Some(text) => (Slice { ptr: text.as_ptr(), len: text.len() }, crate::runtime::TRUE),
        None => (Slice { ptr: ptr::null(), len: 0 }, crate::runtime::FALSE),
    };
    // SAFETY: the out-parameters are admitted and separated from every buffer.
    unsafe { admission::put(segment_out, published) };
    // SAFETY: as above.
    unsafe { admission::put(has_value, flag) };
    let advanced = PreimageTypePathWalk {
        transaction: state.transaction,
        tag: state.tag,
        type_id: state.type_id,
        index: step.1,
        relation_and_source: state.relation_and_source,
    };
    // SAFETY: the carrier is admitted aligned, separated from every buffer and writable.
    unsafe { carrier.cast::<PreimageTypePathWalk>().write(advanced) };
    Ok(())
}

/// The segment at `index` of the path of `type_id` in the proof of the call `source` names, and
/// the index after it.
///
/// # Safety
///
/// The signing transaction and the preimages stay as the init export left them.
unsafe fn stepped<'call>(
    admitted_relation: &AdmittedRelation,
    source: u32,
    type_id: TypeId,
    index: u32,
) -> Result<(Option<&'call [u8]>, u32), Status> {
    let mut walk = PathCursor::resume(type_id, index);
    if source == CONTAINING_CALL {
        // SAFETY: the caller's guarantee passes on.
        let leaf_view = unsafe { admitted_relation.signing.leaf_view() }?;
        let segment = walk.next(&leaf_view).map_err(path_step_status)?;
        return Ok((segment, walk.index()));
    }
    // SAFETY: as above.
    let bound = unsafe { admitted_relation.signing.preimage(&admitted_relation.relation) }
        .map_err(|_unreadable| Status::InvalidArgument)?;
    // SAFETY: as above.
    let leaf_view = unsafe { bound.leaf_view() }?;
    let segment = walk.next(&leaf_view).map_err(path_step_status)?;
    Ok((segment, walk.index()))
}

/// Admits the relation `carrier` holds with the writable and borrowed buffers of a call.
///
/// # Safety
///
/// `carrier` is aligned and readable; the signing transaction its state holds is null or one
/// the init export wrote.
#[inline]
unsafe fn admit_relation<const WRITABLE: usize, const BORROWED: usize>(
    carrier: NonNull<CallPreimageRelation>,
    writable: [Extent; WRITABLE],
    borrowed: [Extent; BORROWED],
) -> Result<AdmittedRelation, Status> {
    // SAFETY: the carrier is aligned and readable; every field of the state takes every bit
    // pattern.
    let state = unsafe { carrier.cast::<RelationReference>().read() };
    // SAFETY: the caller's guarantees pass on.
    let (admitted_relation, _) = unsafe { admit_state_slices(state, &writable, &borrowed) }?;
    Ok(admitted_relation)
}

/// Admits a relation state's owner and index with `writable` and `borrowed` slices without
/// decoding the 20-byte [`Relation`] record.
///
/// # Safety
///
/// The signing transaction the state holds is null or one the init export wrote.
// reason: avoids 20-byte Relation decode and 28-byte sret on callers that only need the owner
// handle and index (Cortex-M33 PR1/PR3).
#[inline(never)]
unsafe fn admit_state_owner(
    state: RelationReference,
    writable: &[Extent],
    borrowed: &[Extent],
) -> Result<(AdmittedSigning, usize, Separated), Status> {
    if state.tag != RELATION_TAG {
        return Err(Status::InvalidArgument);
    }
    // SAFETY: the caller's guarantee passes on.
    let signing = unsafe { signing_transaction::locate(state.transaction()) }?;
    let index = signing_transaction::u32_to_usize(state.index);
    if index >= signing.relation_count() {
        return Err(Status::InvalidArgument);
    }
    let single = if let [only] = writable {
        Some(SingleCheck::new(*only).map_err(Status::ranges)?)
    } else {
        None
    };
    let validated = match single {
        Some(check) => check.finish(),
        None => admission::validate_writable(writable)?,
    };
    // SAFETY: as above.
    let mut separated = unsafe { signing.separate_from_slices(writable, Some(validated)) }?;
    match (single, borrowed) {
        (Some(check), [one]) => {
            separated = check.without(*one).map(SingleCheck::finish).map_err(Status::ranges)?;
        }
        (_, []) => {}
        _ => {
            separated = admission::check_borrowed_slices(writable, borrowed, separated)?;
        }
    }
    Ok((signing, index, separated))
}

/// Admits a relation state with `writable` and `borrowed` slices.
///
/// # Safety
///
/// The signing transaction the state holds is null or one the init export wrote.
#[inline]
unsafe fn admit_state_slices(
    state: RelationReference,
    writable: &[Extent],
    borrowed: &[Extent],
) -> Result<(AdmittedRelation, Separated), Status> {
    // SAFETY: the caller's guarantee passes on.
    let (signing, index, separated) = unsafe { admit_state_owner(state, writable, borrowed) }?;
    let relation = signing.relation(index)?;
    Ok((AdmittedRelation { signing, relation }, separated))
}

/// The status of a failed type path step over a relation's proof.
const fn path_step_status(failure: CursorError) -> Status {
    match failure {
        CursorError::InvalidCursor => Status::InvalidArgument,
        CursorError::UnknownType => Status::MetadataProofIncomplete,
        CursorError::NestingTooDeep => Status::MetadataNestingTooDeep,
        CursorError::InvalidField | CursorError::Malformed => Status::MetadataMalformed,
    }
}

/// The status of a type that does not resolve in a relation's proof.
const fn path_status(failure: QueryError) -> Status {
    match failure {
        QueryError::UnknownType => Status::MetadataProofIncomplete,
        QueryError::Malformed => Status::MetadataMalformed,
    }
}

#[cfg(test)]
mod tests;
