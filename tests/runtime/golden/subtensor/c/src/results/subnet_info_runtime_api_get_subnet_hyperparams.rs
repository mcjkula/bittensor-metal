//! The C layout `BittensorMetalNodeSubtensorSubnetInfoRuntimeApiGetSubnetHyperparams`.

use runtime_interface::registry::pallet_subtensor::rpc_info::subnet_info::subnet_hyperparams;

use crate::results::pallet_subtensor_rpc_info_subnet_info_subnet_hyperparams;

/// The C union storage for the present or absent record.
#[repr(C)]
pub union Payload {
    /// The initialized record for the present tag.
    some: pallet_subtensor_rpc_info_subnet_info_subnet_hyperparams::SubnetHyperparams,
    /// The zeroed payload storage for the absent tag.
    none: [u8; 152],
}

const _: () =
    assert!(size_of::<Payload>() == 152 && align_of::<Payload>() == 8, "the frozen union bytes");

/// The frozen C carrier `BittensorMetalNodeSubtensorSubnetInfoRuntimeApiGetSubnetHyperparams`.
#[repr(C)]
pub struct OptionalSubnetHyperparams {
    /// The SCALE option tag.
    pub kind: u8,
    /// The initialized bytes before the C union.
    pub padding: [u8; 7],
    /// The payload of the active tag.
    pub value: Payload,
}

const _: () = assert!(
    size_of::<OptionalSubnetHyperparams>() == 160
        && align_of::<OptionalSubnetHyperparams>() == 8
        && core::mem::offset_of!(OptionalSubnetHyperparams, value) == 8,
    "the tag and aligned aggregate"
);

impl From<Option<subnet_hyperparams::SubnetHyperparams>> for OptionalSubnetHyperparams {
    fn from(value: Option<subnet_hyperparams::SubnetHyperparams>) -> Self {
        let (kind, value) = match value {
            Some(record) => (1, Payload { some: pallet_subtensor_rpc_info_subnet_info_subnet_hyperparams::SubnetHyperparams::from(record) }),
            None => (0, Payload { none: [0; 152] }),
        };
        Self { kind, padding: [0; 7], value }
    }
}
