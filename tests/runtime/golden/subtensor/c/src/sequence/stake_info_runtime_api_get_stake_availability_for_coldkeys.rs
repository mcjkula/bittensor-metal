//! The C cursor of the sequence `StakeInfoRuntimeApi.get_stake_availability_for_coldkeys`.

use core::ptr::NonNull;

use c::slice;
use c::status::Status;
use runtime_interface::registry::tuples::stake_info_runtime_api_get_stake_availability_for_coldkeys_item::StakeInfoRuntimeApiGetStakeAvailabilityForColdkeysItem;

use crate::registry::tuples::stake_info_runtime_api_get_stake_availability_for_coldkeys_item::StakeInfoRuntimeApiGetStakeAvailabilityForColdkeysItemRecord;
use crate::sequence::{self, Cursor};
use crate::status;

/// The tag of the scale-info sequence type.
const TYPE_TAG: usize = 788;

/// Advances the sequence cursor
/// `BittensorMetalNodeSubtensorStakeInfoRuntimeApiGetStakeAvailabilityForColdkeysCursor` by one
/// item.
///
/// # Safety
///
/// A non-null `cursor` is valid for a read and write of one initialized cursor. Its remaining
/// bytes are valid for reads and stay unwritten throughout the call. Non-null output pointers
/// are valid for writes of their pointees.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_stake_info_runtime_api_get_stake_availability_for_coldkeys_cursor_next(
    cursor: Option<NonNull<Cursor<TYPE_TAG>>>,
    output_item: Option<NonNull<StakeInfoRuntimeApiGetStakeAvailabilityForColdkeysItemRecord>>,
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
    output_item: Option<NonNull<StakeInfoRuntimeApiGetStakeAvailabilityForColdkeysItemRecord>>,
    output_has_item: Option<NonNull<u8>>,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees the cursor and outputs for the call.
    unsafe {
        sequence::advance(cursor, output_item, output_has_item, None, slice::aligned, |input| {
            StakeInfoRuntimeApiGetStakeAvailabilityForColdkeysItem::read(input).map(
                |(value, rest)| {
                    (
                        StakeInfoRuntimeApiGetStakeAvailabilityForColdkeysItemRecord::from(value),
                        rest,
                    )
                },
            )
        })
    }
}
