//! The C cursor of the sequence `Balances.Freezes`.

use core::ptr::NonNull;

use c::slice;
use c::status::Status;

use crate::sequence::{self, Cursor};
use crate::status;

/// The frozen C storage of an uninhabited item.
#[derive(Debug, Clone, Copy)]
#[repr(C, align(8))]
pub struct ItemStorage(
    /// The bytes of one C item.
    pub [u8; 16],
);

const _: () = assert!(
    size_of::<ItemStorage>() == (16) && align_of::<ItemStorage>() == 8,
    "the frozen C item extent and alignment"
);

/// The tag of the scale-info sequence type.
const TYPE_TAG: usize = 446;

/// Advances the sequence cursor `BittensorMetalNodeSubtensorBalancesFreezesCursor` by one item.
///
/// # Safety
///
/// A non-null `cursor` is valid for a read and write of one initialized cursor. Its remaining
/// bytes are valid for reads and stay unwritten throughout the call. Non-null output pointers
/// are valid for writes of their pointees.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_balances_freezes_cursor_next(
    cursor: Option<NonNull<Cursor<TYPE_TAG>>>,
    output_item: Option<NonNull<ItemStorage>>,
    output_has_item: Option<NonNull<u8>>,
) -> Status {
    // SAFETY: the caller guarantees the cursor and outputs for the call.
    status::from_result(unsafe { advance_cursor(cursor, output_item, output_has_item) })
}

/// Admits the cursor and outputs, then decodes one item.
///
/// # Safety
///
/// The caller guarantees the cursor and outputs as required by the C export.
unsafe fn advance_cursor(
    cursor: Option<NonNull<Cursor<TYPE_TAG>>>,
    output_item: Option<NonNull<ItemStorage>>,
    output_has_item: Option<NonNull<u8>>,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees the cursor and outputs for the call.
    unsafe {
        sequence::advance(cursor, output_item, output_has_item, None, slice::aligned, |_input| {
            Err::<(_, &[u8]), ()>(())
        })
    }
}
