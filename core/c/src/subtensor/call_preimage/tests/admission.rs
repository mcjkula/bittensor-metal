//! Reached null and overlap checks on admitted call-preimage cursors.

mod batch;

use core::fmt::Debug;
use core::ptr::NonNull;

use crate::metadata::tests::Carrier;
use crate::status::Status;
use crate::subtensor::call_preimage;
use crate::subtensor::call_preimage::tests::{self, CallPreimageRelation, CursorNode, Signing};

/// The next export over a cursor with one item and a one-byte flag destination.
type Next<Cursor, Item> = unsafe extern "C" fn(
    Option<NonNull<Cursor>>,
    Option<NonNull<Item>>,
    Option<NonNull<u8>>,
) -> Status;

/// Exercises each cursor while the relation and its signing transaction are live.
pub(crate) fn check_cursors(signing: &Signing, relation: CallPreimageRelation) {
    let mut relations = tests::marker_cursor();
    assert_eq!(tests::cursor_init(signing, &mut relations), Status::Ok);
    check(relations, call_preimage::bittensor_metal_subtensor_call_preimage_cursor_next);

    let (status, value) = tests::value_cursor(relation, tests::CONTAINING_CALL);
    assert_eq!(status, Status::Ok);
    check(value, call_preimage::bittensor_metal_subtensor_call_preimage_value_cursor_next);
    batch::check_many(&value);

    let mut probe = value;
    let mut root = CursorNode::ZERO;
    let mut present = crate::subtensor::signing_transaction::tests::MARKER;
    assert_eq!(tests::value_next(&mut probe, &mut root, &mut present), Status::Ok);
    assert_eq!(present, crate::runtime::TRUE);
    batch::check_skip(&probe);
    let (path_status, path) = tests::path_cursor(relation, root.type_id, tests::CONTAINING_CALL);
    assert_eq!(path_status, Status::Ok);
    check(path, call_preimage::bittensor_metal_subtensor_call_preimage_type_path_cursor_next);
}

/// Checks each null argument, each pair of overlapping writable arguments, and a step.
fn check<Cursor: Copy + Debug + Eq, Item>(initial: Cursor, next: Next<Cursor, Item>) {
    let mut cursor = initial;
    let mut item = Carrier::of::<Item>(crate::subtensor::signing_transaction::tests::MARKER);
    let mut present = crate::subtensor::signing_transaction::tests::MARKER;
    for (cursor_present, item_present, flag_present) in
        [(false, true, true), (true, false, true), (true, true, false)]
    {
        let carrier = if cursor_present { Some(NonNull::from(&mut cursor)) } else { None };
        let output = if item_present { item.as_ptr() } else { None };
        let flag = if flag_present { Some(NonNull::from(&mut present)) } else { None };
        // SAFETY: the cursor's owner is live and each non-null output is aligned and writable.
        assert_eq!(unsafe { next(carrier, output, flag) }, Status::InvalidArgument);
        assert_eq!(cursor, initial);
        assert!(
            item.bytes()
                .iter()
                .all(|&byte| byte == crate::subtensor::signing_transaction::tests::MARKER)
        );
        assert_eq!(present, crate::subtensor::signing_transaction::tests::MARKER);
    }
    overlap_cursor_item(initial, next);
    overlap_flag(initial, next);
    // SAFETY: the owners are live and all outputs are valid and disjoint.
    let admitted = unsafe {
        next(Some(NonNull::from(&mut cursor)), item.as_ptr(), Some(NonNull::from(&mut present)))
    };
    assert_eq!(admitted, Status::Ok);
    assert_eq!(present, crate::runtime::TRUE);
}

/// Places each of the two typed carriers within the other.
fn overlap_cursor_item<Cursor: Copy + Debug + Eq, Item>(initial: Cursor, next: Next<Cursor, Item>) {
    let cursor_size = size_of::<Cursor>();
    let step = align_of::<u64>();
    assert!(align_of::<Cursor>() <= step && align_of::<Item>() <= step);
    assert!(cursor_size > step && size_of::<Item>() > step);
    for (cursor_at, item_at) in [(0_usize, step), (step, 0_usize)] {
        let cursor_end = cursor_at.saturating_add(cursor_size);
        let item_end = item_at.saturating_add(size_of::<Item>());
        let mut arena = Carrier::filled(
            cursor_end.max(item_end),
            crate::subtensor::signing_transaction::tests::MARKER,
        );
        arena.put(cursor_at, initial);
        let carrier = arena.at(cursor_at);
        let output = arena.at(item_at);
        let mut present = crate::subtensor::signing_transaction::tests::MARKER;
        // SAFETY: the cursor's owner is live, each carrier fits at its alignment in the
        // arena, and the aliased carriers are rejected before a write.
        let returned = unsafe { next(carrier, output, Some(NonNull::from(&mut present))) };
        assert_eq!(returned, Status::OverlappingRanges);
        assert_eq!(arena.read::<Cursor>(cursor_at), initial);
        let head = arena.bytes().get(..cursor_at).unwrap();
        let tail = arena.bytes().get(cursor_end..).unwrap();
        assert!(
            head.iter()
                .chain(tail)
                .all(|&byte| byte == crate::subtensor::signing_transaction::tests::MARKER)
        );
        assert_eq!(present, crate::subtensor::signing_transaction::tests::MARKER);
    }
}

/// Places the flag at each end of each typed carrier's live extent.
fn overlap_flag<Cursor: Copy + Debug + Eq, Item>(initial: Cursor, next: Next<Cursor, Item>) {
    let mut cursor = Carrier::of::<Cursor>(crate::subtensor::signing_transaction::tests::MARKER);
    cursor.put(0, initial);
    let mut item = Carrier::of::<Item>(crate::subtensor::signing_transaction::tests::MARKER);
    for flag_at in [0, size_of::<Cursor>().saturating_sub(1)] {
        let carrier = cursor.as_ptr();
        let flag = cursor.at(flag_at);
        // SAFETY: the owner and both carriers are live. The flag is inside the readable cursor.
        let returned = unsafe { next(carrier, item.as_ptr(), flag) };
        assert_eq!(returned, Status::OverlappingRanges);
        assert_eq!(cursor.read::<Cursor>(0), initial);
        assert!(
            item.bytes()
                .iter()
                .all(|&byte| byte == crate::subtensor::signing_transaction::tests::MARKER)
        );
    }
    for flag_at in [0, size_of::<Item>().saturating_sub(1)] {
        let output = item.as_ptr();
        let flag = item.at(flag_at);
        // SAFETY: the owner and both carriers are live. The flag is inside the writable item.
        let returned = unsafe { next(cursor.as_ptr(), output, flag) };
        assert_eq!(returned, Status::OverlappingRanges);
        assert_eq!(cursor.read::<Cursor>(0), initial);
        assert!(
            item.bytes()
                .iter()
                .all(|&byte| byte == crate::subtensor::signing_transaction::tests::MARKER)
        );
    }
}
