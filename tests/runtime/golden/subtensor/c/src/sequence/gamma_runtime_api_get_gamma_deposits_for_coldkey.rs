//! The C cursor of the sequence `GammaRuntimeApi.get_gamma_deposits_for_coldkey`.

use core::ptr::NonNull;

use c::slice;
use c::status::Status;
use runtime_interface::registry::pallet_subtensor::rpc_info::gamma_info::gamma_deposit::GammaDeposit;

use crate::registry::pallet_subtensor::rpc_info::gamma_info::gamma_deposit::GammaDepositRecord;
use crate::sequence::{self, Cursor};
use crate::status;

/// The tag of the scale-info sequence type.
const TYPE_TAG: usize = 818;

/// Advances the sequence cursor
/// `BittensorMetalNodeSubtensorGammaRuntimeApiGetGammaDepositsForColdkeyCursor` by one item.
///
/// # Safety
///
/// A non-null `cursor` is valid for a read and write of one initialized cursor. Its remaining
/// bytes are valid for reads and stay unwritten throughout the call. Non-null output pointers
/// are valid for writes of their pointees.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_gamma_runtime_api_get_gamma_deposits_for_coldkey_cursor_next(
    cursor: Option<NonNull<Cursor<TYPE_TAG>>>,
    output_item: Option<NonNull<GammaDepositRecord>>,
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
    output_item: Option<NonNull<GammaDepositRecord>>,
    output_has_item: Option<NonNull<u8>>,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees the cursor and outputs for the call.
    unsafe {
        sequence::advance(cursor, output_item, output_has_item, None, slice::aligned, |input| {
            GammaDeposit::read(input).map(|(value, rest)| (GammaDepositRecord::from(value), rest))
        })
    }
}
