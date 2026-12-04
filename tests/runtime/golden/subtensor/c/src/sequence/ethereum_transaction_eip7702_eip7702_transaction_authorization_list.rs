//! The C cursor of the sequence `Ethereum.Pending`.

use core::ptr::NonNull;

use c::slice;
use c::status::Status;
use runtime_interface::registry::ethereum::transaction::eip7702::authorization_list_item::AuthorizationListItem;

use crate::registry::ethereum::transaction::eip7702::authorization_list_item::AuthorizationListItemRecord;
use crate::sequence::{self, Cursor};
use crate::status;

/// The tag of the scale-info sequence type.
const TYPE_TAG: usize = 345;

/// Advances the sequence cursor
/// `BittensorMetalNodeSubtensorEthereumTransactionEip7702Eip7702TransactionAuthorizationListCursor`
/// by one item.
///
/// # Safety
///
/// A non-null `cursor` is valid for a read and write of one initialized cursor. Its remaining
/// bytes are valid for reads and stay unwritten throughout the call. Non-null output pointers
/// are valid for writes of their pointees.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_ethereum_transaction_eip7702_eip7702_transaction_authorization_list_cursor_next(
    cursor: Option<NonNull<Cursor<TYPE_TAG>>>,
    output_item: Option<NonNull<AuthorizationListItemRecord>>,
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
    output_item: Option<NonNull<AuthorizationListItemRecord>>,
    output_has_item: Option<NonNull<u8>>,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees the cursor and outputs for the call.
    unsafe {
        sequence::advance(cursor, output_item, output_has_item, None, slice::aligned, |input| {
            AuthorizationListItem::decode(input)
                .map(|(item, rest)| (AuthorizationListItemRecord::from(item), rest))
        })
    }
}
