//! The C layout `BittensorMetalNodeSubtensorSubnetInfoRuntimeApiGetSubnetHyperparamsV2`.

use runtime_interface::registry::pallet_subtensor::rpc_info::subnet_info::subnet_hyperparams_v2;

use crate::results::pallet_subtensor_rpc_info_subnet_info_subnet_hyperparams_v2;

/// The C union storage for the present or absent record.
#[repr(C)]
pub union Payload {
    /// The initialized record for the present tag.
    some: pallet_subtensor_rpc_info_subnet_info_subnet_hyperparams_v2::SubnetHyperparamsV2,
    /// The zeroed payload storage for the absent tag.
    none: [u8; 168],
}

const _: () =
    assert!(size_of::<Payload>() == 168 && align_of::<Payload>() == 8, "the frozen union bytes");

/// The frozen C carrier
/// `BittensorMetalNodeSubtensorSubnetInfoRuntimeApiGetSubnetHyperparamsV2`.
#[repr(C)]
pub struct OptionalSubnetHyperparamsV2 {
    /// The SCALE option tag.
    pub kind: u8,
    /// The initialized bytes before the C union.
    pub padding: [u8; 7],
    /// The payload of the active tag.
    pub value: Payload,
}

const _: () = assert!(
    size_of::<OptionalSubnetHyperparamsV2>() == 176
        && align_of::<OptionalSubnetHyperparamsV2>() == 8
        && core::mem::offset_of!(OptionalSubnetHyperparamsV2, value) == 8,
    "the tag and aligned aggregate"
);

impl From<Option<subnet_hyperparams_v2::SubnetHyperparamsV2>> for OptionalSubnetHyperparamsV2 {
    fn from(value: Option<subnet_hyperparams_v2::SubnetHyperparamsV2>) -> Self {
        let (kind, value) = match value {
            Some(record) => (1, Payload { some: pallet_subtensor_rpc_info_subnet_info_subnet_hyperparams_v2::SubnetHyperparamsV2::from(record) }),
            None => (0, Payload { none: [0; 168] }),
        };
        Self { kind, padding: [0; 7], value }
    }
}
