//! The type `pallet_subtensor.rpc_info.stake_info.StakeAvailability`.

use runtime_interface::registry::pallet_subtensor::rpc_info::stake_info::stake_availability::StakeAvailability;
use runtime_interface::sequence::compact::delegate_info_runtime_api_get_delegated_item_field1_field1::DelegateInfoRuntimeApiGetDelegatedItemField1Field1;

/// The fixed C fields of the `StakeAvailabilityRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct StakeAvailabilityRecord {
    /// The `total` field of this event.
    pub total: DelegateInfoRuntimeApiGetDelegatedItemField1Field1,
    /// The `locked` field of this event.
    pub locked: DelegateInfoRuntimeApiGetDelegatedItemField1Field1,
    /// The `available` field of this event.
    pub available: DelegateInfoRuntimeApiGetDelegatedItemField1Field1,
}

const _: () = assert!(
    size_of::<StakeAvailabilityRecord>() == 24 && align_of::<StakeAvailabilityRecord>() == 8,
    "the initialized payload"
);

impl From<StakeAvailability> for StakeAvailabilityRecord {
    fn from(decoded: StakeAvailability) -> Self {
        let StakeAvailability { total, locked, available } = decoded;
        Self { total, locked, available }
    }
}
