//! The type `StakeInfoRuntimeApi.get_stake_availability_for_coldkeys`.

use crate::fixed::DecodeError;
use crate::registry::pallet_subtensor::rpc_info::stake_info::stake_availability::StakeAvailability;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The decoded fields of `StakeInfoRuntimeApi.get_stake_availability_for_coldkeys`.
#[derive(Debug, Clone, Copy)]
pub struct StakeInfoRuntimeApiGetStakeAvailabilityForColdkeysItemField1Item {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: StakeAvailability,
}

impl StakeInfoRuntimeApiGetStakeAvailabilityForColdkeysItemField1Item {
    /// Reads the fields of this composite in SCALE order.
    pub fn read(rest: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (field_0, rest) = NetUid::decode(rest)?;
        let (field_1, rest) = StakeAvailability::read(rest)?;
        Ok((Self { field_0, field_1 }, rest))
    }
}
