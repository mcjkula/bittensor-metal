//! The type `StakeInfoRuntimeApi.get_stake_availability_for_coldkeys`.

use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;
use runtime_interface::registry::tuples::stake_info_runtime_api_get_stake_availability_for_coldkeys_item_field1_item::StakeInfoRuntimeApiGetStakeAvailabilityForColdkeysItemField1Item;

use crate::registry::pallet_subtensor::rpc_info::stake_info::stake_availability::StakeAvailabilityRecord;

/// The fixed C fields of the
/// `StakeInfoRuntimeApiGetStakeAvailabilityForColdkeysItemField1ItemRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct StakeInfoRuntimeApiGetStakeAvailabilityForColdkeysItemField1ItemRecord {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The initialized bytes before `field_1`.
    pub padding_field_1: [u8; 6],
    /// The `field_1` field of this event.
    pub field_1: StakeAvailabilityRecord,
}

const _: () = assert!(
    size_of::<StakeInfoRuntimeApiGetStakeAvailabilityForColdkeysItemField1ItemRecord>() == 32
        && align_of::<StakeInfoRuntimeApiGetStakeAvailabilityForColdkeysItemField1ItemRecord>()
            == 8,
    "the initialized payload"
);

impl From<StakeInfoRuntimeApiGetStakeAvailabilityForColdkeysItemField1Item>
    for StakeInfoRuntimeApiGetStakeAvailabilityForColdkeysItemField1ItemRecord
{
    fn from(decoded: StakeInfoRuntimeApiGetStakeAvailabilityForColdkeysItemField1Item) -> Self {
        let StakeInfoRuntimeApiGetStakeAvailabilityForColdkeysItemField1Item { field_0, field_1 } =
            decoded;
        Self { field_0, padding_field_1: [0; 6], field_1: StakeAvailabilityRecord::from(field_1) }
    }
}
