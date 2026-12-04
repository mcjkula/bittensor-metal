//! The C cursor of the sequence `Ethereum.CurrentReceipts`.

use core::ptr::NonNull;

use c::slice;
use c::status::Status;
use runtime_interface::registry::ethereum::receipt::receipt_v4;

use crate::registry::ethereum::receipt::receipt_v4::ReceiptV4Record;
use crate::sequence::{self, Cursor};
use crate::status;

/// The tag of the scale-info sequence type.
const TYPE_TAG: usize = 580;

/// Advances the sequence cursor `BittensorMetalNodeSubtensorEthereumCurrentReceiptsCursor` by
/// one item.
///
/// # Safety
///
/// A non-null `cursor` is valid for a read and write of one initialized cursor. Its remaining
/// bytes are valid for reads and stay unwritten throughout the call. Non-null output pointers
/// are valid for writes of their pointees.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_ethereum_current_receipts_cursor_next(
    cursor: Option<NonNull<Cursor<TYPE_TAG>>>,
    output_item: Option<NonNull<ReceiptV4Record>>,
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
    output_item: Option<NonNull<ReceiptV4Record>>,
    output_has_item: Option<NonNull<u8>>,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees the cursor and outputs for the call.
    unsafe {
        sequence::advance(cursor, output_item, output_has_item, None, slice::aligned, |input| {
            receipt_v4::read(input).map(|(value, rest)| (ReceiptV4Record::from(value), rest))
        })
    }
}
