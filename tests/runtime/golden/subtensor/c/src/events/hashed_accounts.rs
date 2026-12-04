//! The events of the `HashedAccounts` pallet.

use core::ptr::NonNull;

use c::slice::Slice;
use c::status::Status;
use runtime_interface::events::hashed_accounts::{self, Event};

use crate::{decode, status};

/// Decodes the complete SCALE event of the `HashedAccounts` pallet.
///
/// # Safety
///
/// A non-null nonempty input is valid for a read. A non-null destination holds one writable
/// event.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_event_hashed_accounts_decode(
    encoded: Slice,
    output_value: Option<NonNull<Event>>,
) -> Status {
    // SAFETY: the caller lends the input and the writable event.
    status::from_result(unsafe {
        decode::read_layout(encoded, output_value, hashed_accounts::decode)
    })
}
