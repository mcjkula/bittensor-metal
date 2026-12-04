//! The type `StakeInfoRuntimeApi.get_stake_availability_for_coldkeys`.

use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::tuples::stake_info_runtime_api_get_stake_availability_for_coldkeys_item::StakeInfoRuntimeApiGetStakeAvailabilityForColdkeysItem;

use crate::sequence::Cursor;

/// The fixed C fields of the `StakeInfoRuntimeApiGetStakeAvailabilityForColdkeysItemRecord`
/// variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct StakeInfoRuntimeApiGetStakeAvailabilityForColdkeysItemRecord {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: Cursor<786>,
}

const _: () = assert!(
    size_of::<StakeInfoRuntimeApiGetStakeAvailabilityForColdkeysItemRecord>()
        == if size_of::<usize>() == 4 { 52 } else { 72 }
        && align_of::<StakeInfoRuntimeApiGetStakeAvailabilityForColdkeysItemRecord>()
            == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

impl From<StakeInfoRuntimeApiGetStakeAvailabilityForColdkeysItem<'_>>
    for StakeInfoRuntimeApiGetStakeAvailabilityForColdkeysItemRecord
{
    fn from(decoded: StakeInfoRuntimeApiGetStakeAvailabilityForColdkeysItem<'_>) -> Self {
        let StakeInfoRuntimeApiGetStakeAvailabilityForColdkeysItem { field_0, field_1 } = decoded;
        Self { field_0, field_1: Cursor::<786>::start_counted(&field_1.remaining()) }
    }
}
