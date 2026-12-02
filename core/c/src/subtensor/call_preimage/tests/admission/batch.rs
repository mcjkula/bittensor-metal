//! Null and overlap cases for the batch and skip calls on a live preimage cursor.

use core::ptr::{self, NonNull};

use crate::metadata::node::{CursorNode, CursorNodeMutSlice};
use crate::metadata::tests::Carrier;
use crate::status::Status;
use crate::subtensor::call_preimage::{self, CallPreimageValueCursor};

/// Bytes in an aligned slot, large enough for the cursor or any output.
const SLOT_BYTES: usize = size_of::<CallPreimageValueCursor>();
const _: () = assert!(
    size_of::<CursorNode>() <= SLOT_BYTES
        && align_of::<CallPreimageValueCursor>() <= align_of::<u64>()
        && align_of::<CursorNode>() <= align_of::<u64>()
);

/// Result sentinels outside the cursor hold in every rejected test.
fn assert_unchanged(arena: &Carrier, cursor_at: usize, initial: &CallPreimageValueCursor) {
    assert_eq!(arena.read::<CallPreimageValueCursor>(cursor_at), *initial);
    let head = arena.bytes().get(..cursor_at).unwrap();
    let tail = arena.bytes().get(cursor_at.saturating_add(SLOT_BYTES)..).unwrap();
    assert!(
        head.iter()
            .chain(tail)
            .all(|&byte| byte == crate::subtensor::signing_transaction::tests::MARKER)
    );
}

/// Moves one argument onto a peer, or makes just that argument null.
fn check_many_at(initial: &CallPreimageValueCursor, moved: usize, peer: Option<usize>) {
    let mut arena =
        Carrier::filled(4 * SLOT_BYTES, crate::subtensor::signing_transaction::tests::MARKER);
    let cursor_at = if moved == 0 { peer.unwrap_or(0) * SLOT_BYTES } else { 0 };
    arena.put(cursor_at, *initial);
    let mut arguments = [0, 1, 2, 3].map(|slot| arena.at::<u8>(slot * SLOT_BYTES));
    let placed = peer.and_then(|slot| arguments.get(slot).copied().unwrap());
    *arguments.get_mut(moved).unwrap() = placed;
    let [cursor, nodes, written, done] = arguments;
    let scratch = CursorNodeMutSlice {
        ptr: nodes.map(|start| start.cast::<CursorNode>().as_ptr()).unwrap_or(ptr::null_mut()),
        len: 1,
    };
    // SAFETY: the seed owns a valid walk. All presented buffers hold the required storage.
    let status = unsafe {
        call_preimage::bittensor_metal_subtensor_call_preimage_value_cursor_next_many(
            cursor.map(NonNull::cast),
            scratch,
            written.map(NonNull::cast),
            done,
        )
    };
    let expected = if peer.is_some() { Status::OverlappingRanges } else { Status::InvalidArgument };
    assert_eq!(status, expected, "moved {moved} onto {peer:?}");
    assert_unchanged(&arena, cursor_at, initial);
}

/// Exercises all four pointers and all twelve ordered overlap pairs.
pub(crate) fn check_many(initial: &CallPreimageValueCursor) {
    for moved in 0..4 {
        check_many_at(initial, moved, None);
        for peer in 0..4 {
            if moved != peer {
                check_many_at(initial, moved, Some(peer));
            }
        }
    }
    let mut cursor = *initial;
    let mut item = CursorNode::ZERO;
    let mut written = usize::MAX;
    let mut done = crate::subtensor::signing_transaction::tests::MARKER;
    let scratch = CursorNodeMutSlice { ptr: &raw mut item, len: 1 };
    // SAFETY: the cursor's owner is live and every output is writable and disjoint.
    let status = unsafe {
        call_preimage::bittensor_metal_subtensor_call_preimage_value_cursor_next_many(
            Some(NonNull::from(&mut cursor)),
            scratch,
            Some(NonNull::from(&mut written)),
            Some(NonNull::from(&mut done)),
        )
    };
    assert_eq!(status, Status::Ok);
    assert_eq!(written, 1);
    assert_eq!(done, 0);
}

/// Exercises both arguments while the last visited node has children to skip.
pub(crate) fn check_skip(initial: &CallPreimageValueCursor) {
    let mut arena =
        Carrier::filled(2 * SLOT_BYTES, crate::subtensor::signing_transaction::tests::MARKER);
    arena.put(0, *initial);
    arena.put(SLOT_BYTES, *initial);
    let cursor = arena.as_ptr::<CallPreimageValueCursor>();
    let skipped = arena.at::<u8>(SLOT_BYTES);
    let flag_in_cursor = arena.at::<u8>(0);
    let cursor_at_flag = arena.at::<CallPreimageValueCursor>(SLOT_BYTES);
    for (source, flag, expected) in [
        (None, skipped, Status::InvalidArgument),
        (cursor, None, Status::InvalidArgument),
        (cursor, flag_in_cursor, Status::OverlappingRanges),
        (cursor_at_flag, skipped, Status::OverlappingRanges),
    ] {
        // SAFETY: each admitted cursor fits its slot and has a live owner.
        let status = unsafe {
            call_preimage::bittensor_metal_subtensor_call_preimage_value_cursor_skip(source, flag)
        };
        assert_eq!(status, expected);
        assert_eq!(arena.read::<CallPreimageValueCursor>(0), *initial);
        assert_eq!(arena.read::<CallPreimageValueCursor>(SLOT_BYTES), *initial);
        let bytes = arena.bytes();
        let gap = &bytes[size_of::<CallPreimageValueCursor>()..SLOT_BYTES];
        let tail = &bytes[SLOT_BYTES.saturating_add(size_of::<CallPreimageValueCursor>())..];
        assert!(
            gap.iter()
                .chain(tail)
                .all(|&byte| byte == crate::subtensor::signing_transaction::tests::MARKER)
        );
    }
    let mut live_cursor = *initial;
    let mut live_skipped = crate::subtensor::signing_transaction::tests::MARKER;
    // SAFETY: the initialized cursor and the separate flag remain live.
    let status = unsafe {
        call_preimage::bittensor_metal_subtensor_call_preimage_value_cursor_skip(
            Some(NonNull::from(&mut live_cursor)),
            Some(NonNull::from(&mut live_skipped)),
        )
    };
    assert_eq!(status, Status::Ok);
    assert_eq!(live_skipped, crate::runtime::TRUE);
}
