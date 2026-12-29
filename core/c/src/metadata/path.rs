//! The type path cursor exports over a metadata handle: the walk of a type's path and its step.

use core::ptr::{self, NonNull};

use bittensor_metadata::cursor::CursorError;
use bittensor_metadata::cursor::path::PathCursor;
use bittensor_metadata::decode::QueryError;
use bittensor_metadata::proof::verify::LeafView;
use bittensor_metadata::registry::TypeId;
use bittensor_metadata::registry::path::Path;
use bittensor_metadata::value::Resolver;

use crate::admission;
use crate::metadata::cursor::{self, TypePathCursor, TypePathWalk};
use crate::metadata::handle::Metadata;
use crate::metadata::{proof_transaction, proof_value, query};
use crate::range::Extent;
use crate::slice::{self, Slice};
use crate::status::Status;

/// `BT_BOOL_TRUE`.
const TRUE: u8 = 1;

/// `BT_BOOL_FALSE`.
const FALSE: u8 = 0;

/// Writable buffers of a step: the cursor, the segment and the flag.
pub(crate) const STEP_WRITABLE: usize = 3;

/// The segment a step reads, `None` after the last, and the index after it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct PathStep {
    /// The segment.
    pub segment: Option<Slice>,
    /// The index of the next segment.
    pub index: u32,
}

/// Starts `out_cursor` at the first segment of the path of `type_id`.
///
/// # Safety
///
/// `metadata`, when not null, is a handle `bt_metadata_init` wrote; `out_cursor`, when not null,
/// is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_metadata_type_path_cursor_type_init(
    metadata: Option<NonNull<Metadata>>,
    type_id: u32,
    out_cursor: Option<NonNull<TypePathCursor>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { type_init(metadata, TypeId::new(type_id), out_cursor) })
}

/// Writes the next segment of `cursor` to `out_segment`, and whether there was one to
/// `out_has_value`.
///
/// # Safety
///
/// `cursor`, when not null and aligned, is a cursor an init export wrote, whose handle is
/// unchanged; the out-parameters, when not null, are valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_type_path_cursor_next(
    cursor: Option<NonNull<TypePathCursor>>,
    out_segment: Option<NonNull<Slice>>,
    out_has_value: Option<NonNull<u8>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { next(cursor, out_segment, out_has_value) })
}

/// Starts a type path walk.
///
/// # Safety
///
/// As [`bt_metadata_type_path_cursor_type_init`].
unsafe fn type_init(
    carrier: Option<NonNull<Metadata>>,
    type_id: TypeId,
    output: Option<NonNull<TypePathCursor>>,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees a handle the init export wrote.
    let bound = unsafe { query::admitted_metadata_one(carrier, Extent::pointee(output)) }?;
    let output = slice::aligned(output).map_err(Status::pointer)?;
    // SAFETY: the handle is admitted and its bytes stay as init left them.
    let metadata = unsafe { bound.view() }?;
    let _: Path<'_> = metadata.path(type_id).map_err(status)?;
    let walk = TypePathWalk::new(bound.address(), cursor::METADATA_TYPE_PATH_TAG, type_id);
    // SAFETY: `aligned` checked the carrier's alignment and extent; the caller guarantees it is
    // writable and separated from every buffer.
    unsafe {
        output.write_bytes(0, 1);
    }
    // SAFETY: `TypePathCursor` holds `TypePathWalk` at alignment 8 and `out` is aligned and
    // writable.
    unsafe {
        output.cast::<TypePathWalk>().write(walk);
    }
    Ok(())
}

/// Steps a type path walk.
///
/// # Safety
///
/// As [`bt_type_path_cursor_next`].
unsafe fn next(
    cursor: Option<NonNull<TypePathCursor>>,
    out_segment: Option<NonNull<Slice>>,
    out_has_value: Option<NonNull<u8>>,
) -> Result<(), Status> {
    let mut carrier = slice::aligned(cursor).map_err(Status::pointer)?.cast::<TypePathWalk>();
    // SAFETY: the carrier is admitted aligned and readable; every field of the walk takes every
    // bit pattern.
    let state = unsafe { carrier.as_ref() };
    if state.tag() == cursor::CALL_PREIMAGE_TYPE_PATH_TAG {
        // SAFETY: the caller guarantees a live preimage type-path cursor and valid outputs.
        return unsafe {
            crate::subtensor::call_preimage::type_path_next(cursor, out_segment, out_has_value)
        };
    }
    let segment_out = slice::aligned(out_segment).map_err(Status::pointer)?;
    let has_value = admission::admitted(out_has_value)?;
    let writable =
        [Extent::pointee(cursor), Extent::pointee(out_segment), Extent::pointee(out_has_value)];
    let owner = NonNull::new(state.owner().cast_mut());
    let step = match state.tag() {
        // SAFETY: the caller guarantees the walk's handle is one the init export wrote.
        cursor::METADATA_TYPE_PATH_TAG => unsafe { metadata_step(owner, state, &writable) },
        // SAFETY: as above.
        cursor::PROOF_TRANSACTION_TYPE_PATH_TAG => unsafe {
            transaction_step(owner, state, &writable)
        },
        // SAFETY: as above.
        cursor::PROOF_VALUE_TYPE_PATH_TAG => unsafe { value_step(owner, state, &writable) },
        // SAFETY: as above.
        cursor::SHIELD_TYPE_PATH_TAG => unsafe {
            crate::shield::cursor::type_path_step(owner, state, &writable)
        },
        _ => Err(Status::InvalidArgument),
    }?;
    let (published, flag) = match step.segment {
        Some(text) => (text, TRUE),
        None => (Slice { ptr: ptr::null(), len: 0 }, FALSE),
    };
    // SAFETY: the out-parameters are admitted and separated from every buffer.
    unsafe { admission::put(segment_out, published) };
    // SAFETY: as above.
    unsafe { admission::put(has_value, flag) };
    // SAFETY: the carrier is admitted aligned, separated from every buffer and writable.
    unsafe { carrier.as_mut() }.advance(step.index);
    Ok(())
}

/// Steps a walk over a metadata handle's type.
///
/// # Safety
///
/// `owner`, when not null and aligned, addresses a handle `bt_metadata_init`
/// wrote, which stays as it left it.
unsafe fn metadata_step(
    owner: Option<NonNull<u8>>,
    state: &TypePathWalk,
    writable: &[Extent; STEP_WRITABLE],
) -> Result<PathStep, Status> {
    // SAFETY: the caller guarantees the handle is one the init export wrote.
    let (bound, _) =
        unsafe { query::admitted_metadata_slices(owner.map(NonNull::cast), writable, &[]) }?;
    // SAFETY: as above.
    let metadata = unsafe { bound.view() }?;
    stepped_with(&metadata, state, Status::RuntimeUnknownType, Status::MetadataMalformed)
}

/// Steps a walk over a proof transaction's type.
///
/// # Safety
///
/// `owner`, when not null and aligned, addresses a handle
/// `bt_metadata_proof_transaction_init` wrote, whose buffers stay as it left them.
// reason: stack-frame barrier separating the proof transaction path frame from 2 sibling arms
// on Cortex-M33.
#[inline(never)]
unsafe fn transaction_step(
    owner: Option<NonNull<u8>>,
    state: &TypePathWalk,
    writable: &[Extent; STEP_WRITABLE],
) -> Result<PathStep, Status> {
    // SAFETY: the caller guarantees the handle is one the init export wrote.
    let (bound, _) = unsafe {
        proof_transaction::admitted_transaction_slices(owner.map(NonNull::cast), writable)
    }?;
    // SAFETY: as above.
    let leaf_view = unsafe { bound.leaf_view() }?;
    stepped_leaf(&leaf_view, state, Status::MetadataProofIncomplete, Status::MetadataMalformed)
}

/// Steps a walk over a proof value's type.
///
/// # Safety
///
/// `owner`, when not null and aligned, addresses a handle
/// `bt_metadata_proof_value_init` wrote, whose buffers stay as it left them.
// reason: stack-frame barrier separating the proof value path frame from 2 sibling arms on
// Cortex-M33.
#[inline(never)]
unsafe fn value_step(
    owner: Option<NonNull<u8>>,
    state: &TypePathWalk,
    writable: &[Extent; STEP_WRITABLE],
) -> Result<PathStep, Status> {
    // SAFETY: the caller guarantees the handle is one the init export wrote.
    let (bound, _) =
        unsafe { proof_value::admitted_value_slices(owner.map(NonNull::cast), writable) }?;
    // SAFETY: as above.
    let leaf_view = unsafe { bound.leaf_view() }?;
    stepped_leaf(&leaf_view, state, Status::MetadataProofIncomplete, Status::MetadataMalformed)
}

/// Reads the segment at the walk's index from a proof [`LeafView`], shared by proof-backed path
/// owners so status mapping is emitted once.
// reason: 1 non-inlined wrapper serves all proof-backed type-path owners on Cortex-M33.
#[inline(never)]
pub(crate) fn stepped_leaf(
    resolver: &LeafView<'_>,
    state: &TypePathWalk,
    unknown: Status,
    malformed: Status,
) -> Result<PathStep, Status> {
    stepped_with(resolver, state, unknown, malformed)
}

/// Reads the segment at the walk's index from `resolver`, mapping an absent type to `unknown` and
/// malformed data to `malformed`.
pub(crate) fn stepped_with<'bytes, R: Resolver<'bytes>>(
    resolver: &R,
    state: &TypePathWalk,
    unknown: Status,
    malformed: Status,
) -> Result<PathStep, Status> {
    let mut walk = PathCursor::resume(state.type_id(), state.index());
    let segment = walk.next(resolver).map_err(|failure| match failure {
        CursorError::InvalidCursor => Status::InvalidArgument,
        CursorError::UnknownType => unknown,
        CursorError::NestingTooDeep => Status::MetadataNestingTooDeep,
        CursorError::InvalidField | CursorError::Malformed => malformed,
    })?;
    let published = segment.map(|text| Slice { ptr: text.as_ptr(), len: text.len() });
    Ok(PathStep { segment: published, index: walk.index() })
}

/// The status of a failed path lookup.
const fn status(failure: QueryError) -> Status {
    match failure {
        QueryError::UnknownType => Status::RuntimeUnknownType,
        QueryError::Malformed => Status::MetadataMalformed,
    }
}

#[cfg(test)]
mod tests {

    use super::*;
    use crate::metadata::tests::{self, Carrier, Draws, Opened};

    /// Offset of the tag in a type path walk, after the handle address.
    const TAG: usize = size_of::<usize>();

    /// Offset of the next segment's index, after the tag and the type.
    const INDEX: usize = TYPE + size_of::<u32>();

    /// A segment a failed step leaves in place.
    const UNTOUCHED: Slice = Slice { ptr: ptr::without_provenance(8), len: 0xA5A5 };

    /// The path of `Balances.TotalIssuance`'s type.
    const BALANCE_PATH: [&[u8]; 3] = [b"subtensor_runtime_common", b"currency", b"TaoBalance"];

    /// Rounds of a test of drawn bytes.
    const ROUNDS: u32 = 64;

    /// Offset of the type whose path a walk reads, after the tag.
    const TYPE: usize = TAG + size_of::<u32>();

    /// Segment index beyond the three-segment balance path.
    const BEYOND_PATH_INDEX: u32 = 4;

    /// The type of `Balances.TotalIssuance`.
    fn total_issuance(opened: &Opened) -> u32 {
        opened.metadata().storage_value_type(b"Balances", b"TotalIssuance").unwrap().get()
    }

    /// Starts `cursor` on the path of `type_id`.
    fn type_init(opened: &Opened, type_id: u32, cursor: &mut Carrier) -> Status {
        // SAFETY: every buffer outlives the call; the handle is one init wrote.
        unsafe { bt_metadata_type_path_cursor_type_init(opened.handle(), type_id, cursor.as_ptr()) }
    }

    /// Steps `cursor` into `segment` and `has_value`.
    fn step(cursor: &mut Carrier, segment: &mut Slice, has_value: &mut u8) -> Status {
        // SAFETY: every buffer outlives the call; the cursor is tested as given.
        unsafe {
            bt_type_path_cursor_next(
                cursor.as_ptr(),
                Some(NonNull::from(segment)),
                Some(NonNull::from(has_value)),
            )
        }
    }

    /// Asserts that a step rejects `forged` and leaves every output.
    fn expect_invalid(forged: &Carrier) {
        let mut cursor = forged.clone();
        let mut segment = UNTOUCHED;
        let mut has_value = tests::MARKER;
        assert_eq!(step(&mut cursor, &mut segment, &mut has_value), Status::InvalidArgument);
        assert_eq!(&cursor, forged);
        assert_eq!(
            (segment.ptr, segment.len, has_value),
            (UNTOUCHED.ptr, UNTOUCHED.len, tests::MARKER)
        );
    }

    #[test]
    fn a_zeroed_type_path_cursor_is_rejected() {
        expect_invalid(&Carrier::of::<TypePathCursor>(0));
    }

    #[test]
    fn random_type_path_cursor_bytes_reach_a_boundary_error() {
        let opened = Opened::pinned();
        let mut draws = Draws::new(0x5459_5043);
        for _ in 0..ROUNDS {
            let mut forged = Carrier::of::<TypePathCursor>(0);
            for byte in forged.bytes_mut() {
                *byte = draws.byte();
            }
            expect_invalid(&forged);
            forged.put::<u32>(TAG, cursor::METADATA_TYPE_PATH_TAG);
            for owner in [0, opened.address() + 1] {
                forged.put::<usize>(0, owner);
                expect_invalid(&forged);
            }
        }
    }

    #[test]
    fn random_indexes_over_a_real_handle_reach_a_status() {
        let opened = Opened::pinned();
        let mut initial = Carrier::of::<TypePathCursor>(0);
        assert_eq!(type_init(opened, total_issuance(opened), &mut initial), Status::Ok);
        let mut draws = Draws::new(0x5054_5043);
        for _ in 0..ROUNDS {
            let mut forged = initial.clone();
            forged.put::<u32>(TYPE, draws.word());
            forged.put::<u32>(INDEX, draws.word());
            let mut segment = UNTOUCHED;
            let mut has_value = tests::MARKER;
            let before = forged.clone();
            if step(&mut forged, &mut segment, &mut has_value) != Status::Ok {
                assert_eq!(forged, before);
                assert_eq!((segment.len, has_value), (UNTOUCHED.len, tests::MARKER));
            }
        }
    }

    #[test]
    fn type_path_cursor_is_copyable_and_rejects_unknown_type_atomically() {
        let opened = Opened::pinned();
        let type_id = total_issuance(opened);
        let mut path = Carrier::of::<TypePathCursor>(0);
        assert_eq!(type_init(opened, type_id, &mut path), Status::Ok);
        let mut copy = path.clone();
        for expected in BALANCE_PATH {
            for cursor in [&mut path, &mut copy] {
                let mut segment = UNTOUCHED;
                let mut has_value = FALSE;
                assert_eq!(step(cursor, &mut segment, &mut has_value), Status::Ok);
                assert_eq!(has_value, TRUE);
                // SAFETY: the segment borrows the pinned metadata.
                assert_eq!(unsafe { admission::input(segment) }.unwrap(), expected);
            }
        }
        let mut segment = UNTOUCHED;
        let mut has_value = TRUE;
        assert_eq!(step(&mut path, &mut segment, &mut has_value), Status::Ok);
        assert_eq!((segment.ptr, segment.len, has_value), (ptr::null(), 0, FALSE));
        let unknown = opened.metadata().type_count();
        let mut unknown_path = Carrier::of::<TypePathCursor>(tests::MARKER);
        assert_eq!(type_init(opened, unknown, &mut unknown_path), Status::RuntimeUnknownType);
        assert_eq!(unknown_path, Carrier::of::<TypePathCursor>(tests::MARKER));
        let mut forged = copy;
        forged.put::<u32>(TYPE, unknown);
        let forged_before = forged.clone();
        let mut forged_segment = UNTOUCHED;
        let mut forged_has_value = tests::MARKER;
        assert_eq!(
            step(&mut forged, &mut forged_segment, &mut forged_has_value),
            Status::RuntimeUnknownType
        );
        assert_eq!(forged, forged_before);
        assert_eq!(
            (forged_segment.ptr, forged_segment.len, forged_has_value),
            (UNTOUCHED.ptr, UNTOUCHED.len, tests::MARKER)
        );
        let mut aliased = Carrier::of::<TypePathCursor>(0);
        assert_eq!(type_init(opened, type_id, &mut aliased), Status::Ok);
        let aliased_before = aliased.clone();
        let mut aliased_has_value = tests::MARKER;
        // SAFETY: the segment output aliases the cursor, which the export rejects before writing.
        let status = unsafe {
            bt_type_path_cursor_next(
                aliased.as_ptr(),
                aliased.as_ptr(),
                Some(NonNull::from(&mut aliased_has_value)),
            )
        };
        assert_eq!((status, aliased_has_value), (Status::OverlappingRanges, tests::MARKER));
        assert_eq!(aliased, aliased_before);
    }

    #[test]
    fn type_path_cursor_rejects_a_forged_index_beyond_the_authenticated_path() {
        let opened = Opened::pinned();
        let mut cursor = Carrier::of::<TypePathCursor>(0);
        assert_eq!(type_init(opened, total_issuance(opened), &mut cursor), Status::Ok);
        cursor.put::<u32>(INDEX, BEYOND_PATH_INDEX);
        expect_invalid(&cursor);
    }

    #[test]
    fn type_path_cursor_rejects_forged_owner_addresses() {
        let opened = Opened::of(subtensor_metadata::METADATA);
        let mut copied = Carrier::copied(opened.handle_bytes());
        let copy_address = copied.as_ptr::<u8>().unwrap().expose_provenance().get();
        let mut initial = Carrier::of::<TypePathCursor>(0);
        assert_eq!(type_init(&opened, total_issuance(&opened), &mut initial), Status::Ok);
        for word in [0, opened.address() + 1, copy_address] {
            let mut forged = initial.clone();
            forged.put::<usize>(0, word);
            expect_invalid(&forged);
        }
    }
}
