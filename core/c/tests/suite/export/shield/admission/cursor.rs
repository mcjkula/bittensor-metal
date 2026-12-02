//! Reached null and overlap checks for Shield signing-message, outer-extension, cursor-init,
//! and cursor-step exports (48 remaining census rows).

use core::fmt::Debug;
use core::ptr::{self, NonNull};

use c::metadata::node::{CursorNode, CursorNodeMutSlice};
use c::metadata::proof_transaction::ProofTransactionExtension;
use c::shield::cursor::{self, ShieldTransactionTypePathCursor, ShieldTransactionValueCursor};
use c::shield::{ShieldEncryptedTransaction, ShieldTransaction, seal, view};
use c::slice::MutSlice;
use c::status::Status;

use crate::export::shield::admission::{self, LiveEncrypted, LiveShield};
use crate::support;
use crate::support::slots::{self, Room, Slots};

/// A three-argument `(cursor, out_item, out_has_value)` cursor-step export.
type StepExport<Cursor, Item> = unsafe extern "C" fn(
    Option<NonNull<Cursor>>,
    Option<NonNull<Item>>,
    Option<NonNull<u8>>,
) -> Status;

/// A three-argument `(handle, out, out_written)` signing-message export.
type MessageExport<Handle> =
    unsafe extern "C" fn(Option<NonNull<Handle>>, MutSlice, Option<NonNull<usize>>) -> Status;

const _: () = assert!(
    admission::MESSAGE_ROOM <= slots::HEADROOM,
    "message output fits within handle headroom"
);

/// Checks all 7 null and overlap cases plus disjoint `Status::Ok` control for a message export.
#[track_caller]
fn check_message<Handle>(workspace: &Room, export: MessageExport<Handle>) {
    let slots = Slots::new(2, admission::MESSAGE_ROOM);
    let defaults = [workspace.start(), slots.ptr(0), slots.ptr(1)];
    let before_slots = slots.snapshot();
    let before_tx = workspace.snapshot();
    for null_arg in 0..3 {
        let mut pointers = defaults;
        pointers[null_arg] = ptr::null_mut();
        // SAFETY: non-null pointers lie in `workspace` or `slots`; null rejects before writes.
        let status = unsafe {
            export(
                NonNull::new(pointers[0].cast()),
                MutSlice { ptr: pointers[1], len: admission::MESSAGE_ROOM },
                NonNull::new(pointers[2].cast()),
            )
        };
        assert_eq!(status, Status::InvalidArgument, "message null {null_arg}");
        slots.assert_unchanged(&before_slots, "message null");
        workspace.assert_unchanged(&before_tx, "message null");
    }
    for moved in [1_usize, 2] {
        for peer in 0..3 {
            if moved == peer {
                continue;
            }
            let mut pointers = defaults;
            pointers[moved] = defaults[peer];
            // SAFETY: overlapped ranges fit inside their target buffers and reject before writes.
            let status = unsafe {
                export(
                    NonNull::new(pointers[0].cast()),
                    MutSlice { ptr: pointers[1], len: admission::MESSAGE_ROOM },
                    NonNull::new(pointers[2].cast()),
                )
            };
            assert_eq!(status, Status::OverlappingRanges, "message overlap {moved} onto {peer}");
            slots.assert_unchanged(&before_slots, "message overlap");
            workspace.assert_unchanged(&before_tx, "message overlap");
        }
    }
    // SAFETY: all three arguments are valid and disjoint.
    let status = unsafe {
        export(
            workspace.handle(),
            MutSlice { ptr: slots.ptr(0), len: admission::MESSAGE_ROOM },
            slots.at(1),
        )
    };
    assert_eq!(status, Status::Ok);
    assert!(slots.read_value::<usize>(1) > 0);
}

/// Checks null, overlap, and disjoint control for `(handle, scalar, out)` exports.
#[track_caller]
fn check_indexed_init<Handle, Index: Copy, Out: Copy>(
    workspace: &Room,
    index: Index,
    export: unsafe extern "C" fn(Option<NonNull<Handle>>, Index, Option<NonNull<Out>>) -> Status,
) -> Out {
    let slots = Slots::new(1, size_of::<Out>());
    assert!(size_of::<Out>() <= slots::HEADROOM);
    let before_slots = slots.snapshot();
    let before_tx = workspace.snapshot();
    // SAFETY: null handle with valid destination.
    assert_eq!(unsafe { export(None, index, slots.at(0)) }, Status::InvalidArgument);
    slots.assert_unchanged(&before_slots, "indexed init null handle");
    // SAFETY: live handle with null destination.
    assert_eq!(unsafe { export(workspace.handle(), index, None) }, Status::InvalidArgument);
    workspace.assert_unchanged(&before_tx, "indexed init null out");
    // SAFETY: destination placed at the transaction workspace, which has headroom for `Out`.
    let overlapped = unsafe { export(workspace.handle(), index, workspace.handle()) };
    assert_eq!(overlapped, Status::OverlappingRanges);
    slots.assert_unchanged(&before_slots, "indexed init overlap");
    workspace.assert_unchanged(&before_tx, "indexed init overlap");
    // SAFETY: live handle and disjoint aligned destination.
    assert_eq!(unsafe { export(workspace.handle(), index, slots.at(0)) }, Status::Ok);
    slots.read_value(0)
}

/// Checks null, overlap, and disjoint control for `(handle, out)` cursor init exports.
#[track_caller]
fn check_pair_init<Handle, Out: Copy>(
    workspace: &Room,
    export: unsafe extern "C" fn(Option<NonNull<Handle>>, Option<NonNull<Out>>) -> Status,
) -> Out {
    let slots = Slots::new(1, size_of::<Out>());
    assert!(size_of::<Out>() <= slots::HEADROOM);
    let before_slots = slots.snapshot();
    let before_tx = workspace.snapshot();
    // SAFETY: null handle with valid destination.
    assert_eq!(unsafe { export(None, slots.at(0)) }, Status::InvalidArgument);
    slots.assert_unchanged(&before_slots, "pair init null handle");
    // SAFETY: live handle with null destination.
    assert_eq!(unsafe { export(workspace.handle(), None) }, Status::InvalidArgument);
    workspace.assert_unchanged(&before_tx, "pair init null out");
    // SAFETY: destination placed at the transaction workspace, which has headroom for `Out`.
    let overlapped = unsafe { export(workspace.handle(), workspace.handle()) };
    assert_eq!(overlapped, Status::OverlappingRanges);
    slots.assert_unchanged(&before_slots, "pair init overlap");
    workspace.assert_unchanged(&before_tx, "pair init overlap");
    // SAFETY: live handle and disjoint aligned destination.
    assert_eq!(unsafe { export(workspace.handle(), slots.at(0)) }, Status::Ok);
    slots.read_value(0)
}

/// Checks all 3 null cases, all 6 ordered overlap pairs, and disjoint step for a 3-arg cursor.
#[track_caller]
fn check_cursor_next<Cursor: Copy + Debug + Eq, Item>(
    initial: Cursor,
    export: StepExport<Cursor, Item>,
) {
    let stride = size_of::<Cursor>().max(size_of::<Item>());
    let slots = Slots::new(3, stride);
    let defaults = [slots.ptr(0), slots.ptr(1), slots.ptr(2)];
    for null_arg in 0..3 {
        slots.fill_slot(0, support::MARKER);
        slots.fill_slot(1, support::MARKER);
        slots.fill_slot(2, support::MARKER);
        slots.put_value(0, initial);
        let before = slots.snapshot();
        let mut pointers = defaults;
        pointers[null_arg] = ptr::null_mut();
        // SAFETY: cursor owner is live and every non-null destination fits its slot.
        let status = unsafe {
            export(
                NonNull::new(pointers[0].cast()),
                NonNull::new(pointers[1].cast()),
                NonNull::new(pointers[2].cast()),
            )
        };
        assert_eq!(status, Status::InvalidArgument, "cursor next null {null_arg}");
        slots.assert_unchanged(&before, "cursor next null");
    }
    for moved in 0..3 {
        for peer in 0..3 {
            if moved == peer {
                continue;
            }
            slots.fill_slot(0, support::MARKER);
            slots.fill_slot(1, support::MARKER);
            slots.fill_slot(2, support::MARKER);
            let cursor_slot = if moved == 0 { peer } else { 0 };
            slots.put_value(cursor_slot, initial);
            let before = slots.snapshot();
            let mut pointers = defaults;
            pointers[moved] = defaults[peer];
            // SAFETY: cursor state is valid at `cursor_slot`; overlaps reject before writes.
            let status = unsafe {
                export(
                    NonNull::new(pointers[0].cast()),
                    NonNull::new(pointers[1].cast()),
                    NonNull::new(pointers[2].cast()),
                )
            };
            assert_eq!(status, Status::OverlappingRanges, "cursor next {moved} onto {peer}");
            slots.assert_unchanged(&before, "cursor next overlap");
        }
    }
    slots.fill_slot(0, support::MARKER);
    slots.fill_slot(1, support::MARKER);
    slots.fill_slot(2, support::MARKER);
    slots.put_value(0, initial);
    // SAFETY: cursor owner is live and all three slots are valid and disjoint.
    let status = unsafe { export(slots.at(0), slots.at(1), slots.at(2)) };
    assert_eq!(status, Status::Ok);
    assert_eq!(slots.read_value::<u8>(2), 1);
}

/// Checks all 4 null cases, all 12 ordered overlap pairs, and disjoint step for `next_many`.
#[track_caller]
fn check_cursor_next_many(initial: &ShieldTransactionValueCursor) {
    let stride = size_of::<ShieldTransactionValueCursor>().max(size_of::<CursorNode>());
    let slots = Slots::new(4, stride);
    let defaults = [slots.ptr(0), slots.ptr(1), slots.ptr(2), slots.ptr(3)];
    for null_arg in 0..4 {
        for slot in 0..4 {
            slots.fill_slot(slot, support::MARKER);
        }
        slots.put_value(0, *initial);
        let before = slots.snapshot();
        let mut pointers = defaults;
        pointers[null_arg] = ptr::null_mut();
        // SAFETY: cursor owner is live and non-null destinations fit their slots.
        let status = unsafe {
            cursor::bittensor_metal_shield_transaction_value_cursor_next_many(
                NonNull::new(pointers[0].cast()),
                CursorNodeMutSlice { ptr: pointers[1].cast(), len: 1 },
                NonNull::new(pointers[2].cast()),
                NonNull::new(pointers[3].cast()),
            )
        };
        assert_eq!(status, Status::InvalidArgument, "next_many null {null_arg}");
        slots.assert_unchanged(&before, "next_many null");
    }
    for moved in 0..4 {
        for peer in 0..4 {
            if moved == peer {
                continue;
            }
            for slot in 0..4 {
                slots.fill_slot(slot, support::MARKER);
            }
            let cursor_slot = if moved == 0 { peer } else { 0 };
            slots.put_value(cursor_slot, *initial);
            let before = slots.snapshot();
            let mut pointers = defaults;
            pointers[moved] = defaults[peer];
            // SAFETY: cursor state is valid at `cursor_slot`; overlaps reject before writes.
            let status = unsafe {
                cursor::bittensor_metal_shield_transaction_value_cursor_next_many(
                    NonNull::new(pointers[0].cast()),
                    CursorNodeMutSlice { ptr: pointers[1].cast(), len: 1 },
                    NonNull::new(pointers[2].cast()),
                    NonNull::new(pointers[3].cast()),
                )
            };
            assert_eq!(status, Status::OverlappingRanges, "next_many {moved} onto {peer}");
            slots.assert_unchanged(&before, "next_many overlap");
        }
    }
    for slot in 0..4 {
        slots.fill_slot(slot, support::MARKER);
    }
    slots.put_value(0, *initial);
    // SAFETY: cursor owner is live and all four slots are valid and disjoint.
    let status = unsafe {
        cursor::bittensor_metal_shield_transaction_value_cursor_next_many(
            slots.at(0),
            CursorNodeMutSlice { ptr: slots.ptr(1).cast(), len: 1 },
            slots.at(2),
            slots.at(3),
        )
    };
    assert_eq!(status, Status::Ok);
    assert_eq!(slots.read_value::<usize>(2), 1);
}

/// Checks both null cases, both ordered overlap pairs, and disjoint control for `skip`.
#[track_caller]
fn check_cursor_skip(initial: &ShieldTransactionValueCursor) {
    let mut stepped = *initial;
    let mut node = CursorNode::ZERO;
    let mut has_value = 0_u8;
    // SAFETY: `stepped` is a live cursor over the outer call; stepping lands on a container node.
    let advanced = unsafe {
        cursor::bittensor_metal_shield_transaction_value_cursor_next(
            Some(NonNull::from(&mut stepped)),
            Some(NonNull::from(&mut node)),
            Some(NonNull::from(&mut has_value)),
        )
    };
    assert_eq!(advanced, Status::Ok);
    assert_eq!(has_value, 1);
    let slots = Slots::new(2, size_of::<ShieldTransactionValueCursor>());
    let defaults = [slots.ptr(0), slots.ptr(1)];
    for null_arg in 0..2 {
        slots.fill_slot(0, support::MARKER);
        slots.fill_slot(1, support::MARKER);
        slots.put_value(0, stepped);
        let before = slots.snapshot();
        let mut pointers = defaults;
        pointers[null_arg] = ptr::null_mut();
        // SAFETY: cursor owner is live and non-null argument fits its slot.
        let status = unsafe {
            cursor::bittensor_metal_shield_transaction_value_cursor_skip(
                NonNull::new(pointers[0].cast()),
                NonNull::new(pointers[1].cast()),
            )
        };
        assert_eq!(status, Status::InvalidArgument, "skip null {null_arg}");
        slots.assert_unchanged(&before, "skip null");
    }
    for (moved, peer) in [(0_usize, 1_usize), (1, 0)] {
        slots.fill_slot(0, support::MARKER);
        slots.fill_slot(1, support::MARKER);
        let cursor_slot = if moved == 0 { peer } else { 0 };
        slots.put_value(cursor_slot, stepped);
        let before = slots.snapshot();
        let mut pointers = defaults;
        pointers[moved] = defaults[peer];
        // SAFETY: cursor state is valid at `cursor_slot`; overlaps reject before writes.
        let status = unsafe {
            cursor::bittensor_metal_shield_transaction_value_cursor_skip(
                NonNull::new(pointers[0].cast()),
                NonNull::new(pointers[1].cast()),
            )
        };
        assert_eq!(status, Status::OverlappingRanges, "skip {moved} onto {peer}");
        slots.assert_unchanged(&before, "skip overlap");
    }
    slots.fill_slot(0, support::MARKER);
    slots.fill_slot(1, support::MARKER);
    slots.put_value(0, stepped);
    // SAFETY: cursor owner is live and both slots are valid and disjoint.
    let status = unsafe {
        cursor::bittensor_metal_shield_transaction_value_cursor_skip(slots.at(0), slots.at(1))
    };
    assert_eq!(status, Status::Ok);
    assert_eq!(slots.read_value::<u8>(1), 1);
}

/// Checks the five pre-encryption Shield message, outer-extension, and cursor-init exports.
#[track_caller]
pub(crate) fn check_initial(shield: &LiveShield) {
    let call_type = shield.call_type_id();
    check_message::<ShieldTransaction>(
        shield.workspace(),
        view::bittensor_metal_shield_transaction_inner_signing_message_encode,
    );
    let _: ProofTransactionExtension = check_indexed_init::<ShieldTransaction, usize, _>(
        shield.workspace(),
        0,
        view::bittensor_metal_shield_transaction_outer_extension,
    );
    let _: ShieldTransactionValueCursor = check_indexed_init::<ShieldTransaction, usize, _>(
        shield.workspace(),
        0,
        cursor::bittensor_metal_shield_transaction_outer_extension_value_cursor_init,
    );
    let _: ShieldTransactionValueCursor = check_indexed_init::<ShieldTransaction, usize, _>(
        shield.workspace(),
        0,
        cursor::bittensor_metal_shield_transaction_outer_implicit_value_cursor_init,
    );
    let _: ShieldTransactionTypePathCursor = check_indexed_init::<ShieldTransaction, u32, _>(
        shield.workspace(),
        call_type,
        cursor::bittensor_metal_shield_transaction_outer_type_path_cursor_type_init,
    );
}

/// Checks the seven post-encryption Shield message, cursor-init, and cursor-step exports.
#[track_caller]
pub(crate) fn check_encrypted(encrypted: &LiveEncrypted) {
    check_message::<ShieldEncryptedTransaction>(
        encrypted.workspace(),
        seal::bittensor_metal_shield_encrypted_transaction_outer_signing_message_encode,
    );
    let path_cursor: ShieldTransactionTypePathCursor = check_indexed_init::<
        ShieldEncryptedTransaction,
        u32,
        _,
    >(
        encrypted.workspace(),
        encrypted.call_type_id(),
        cursor::bittensor_metal_shield_encrypted_transaction_outer_call_type_path_cursor_type_init,
    );
    let value_cursor: ShieldTransactionValueCursor = check_pair_init::<ShieldEncryptedTransaction, _>(
        encrypted.workspace(),
        cursor::bittensor_metal_shield_encrypted_transaction_outer_call_value_cursor_init,
    );
    check_cursor_next(
        path_cursor,
        cursor::bittensor_metal_shield_transaction_type_path_cursor_next,
    );
    check_cursor_next(value_cursor, cursor::bittensor_metal_shield_transaction_value_cursor_next);
    check_cursor_next_many(&value_cursor);
    check_cursor_skip(&value_cursor);
}
