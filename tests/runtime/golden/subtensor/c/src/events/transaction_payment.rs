//! The events of the `TransactionPayment` pallet.

use core::ptr::NonNull;

use c::slice::Slice;
use c::status::Status;
use runtime_interface::events::transaction_payment::{self, Event};

use crate::{decode, status};

/// Decodes the complete SCALE event of the `TransactionPayment` pallet.
///
/// # Safety
///
/// A non-null nonempty input is valid for a read. A non-null destination holds one writable
/// event.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_event_transaction_payment_decode(
    encoded: Slice,
    output_value: Option<NonNull<Event>>,
) -> Status {
    // SAFETY: the caller lends the input and the writable event.
    status::from_result(unsafe {
        decode::read_layout(encoded, output_value, transaction_payment::decode)
    })
}
