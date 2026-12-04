//! The C layout
//! `BittensorMetalNodeSubtensorStakeInfoRuntimeApiGetStakeInfoForHotkeyColdkeyNetuid`.

use runtime_interface::registry::pallet_subtensor::rpc_info::stake_info::stake;

use crate::results::pallet_subtensor_rpc_info_stake_info_stake;

/// The C union storage for the present or absent record.
#[repr(C)]
pub union Payload {
    /// The initialized record for the present tag.
    some: pallet_subtensor_rpc_info_stake_info_stake::Stake,
    /// The zeroed payload storage for the absent tag.
    none: [u8; 120],
}

const _: () =
    assert!(size_of::<Payload>() == 120 && align_of::<Payload>() == 8, "the frozen union bytes");

/// The frozen C carrier
/// `BittensorMetalNodeSubtensorStakeInfoRuntimeApiGetStakeInfoForHotkeyColdkeyNetuid`.
#[repr(C)]
pub struct OptionalStake {
    /// The SCALE option tag.
    pub kind: u8,
    /// The initialized bytes before the C union.
    pub padding: [u8; 7],
    /// The payload of the active tag.
    pub value: Payload,
}

const _: () = assert!(
    size_of::<OptionalStake>() == 128
        && align_of::<OptionalStake>() == 8
        && core::mem::offset_of!(OptionalStake, value) == 8,
    "the tag and aligned aggregate"
);

impl From<Option<stake::Stake>> for OptionalStake {
    fn from(value: Option<stake::Stake>) -> Self {
        let (kind, value) = match value {
            Some(record) => (
                1,
                Payload { some: pallet_subtensor_rpc_info_stake_info_stake::Stake::from(record) },
            ),
            None => (0, Payload { none: [0; 120] }),
        };
        Self { kind, padding: [0; 7], value }
    }
}
