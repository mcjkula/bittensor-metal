//! The type `pallet_subtensor.rpc_info.metagraph.SelectiveMetagraph.group_6`.

use runtime_interface::registry::pallet_subtensor::rpc_info::metagraph::selective_metagraph::group_6::Group6;

use crate::registry::variants::pallet_subtensor_rpc_info_metagraph_selective_metagraph_emission::OptionKindRecord;

/// The fixed C fields of the `Group6Record` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Group6Record {
    /// The `collateral_min` field of this event.
    pub collateral_min: OptionKindRecord,
    /// The `collateral_earned` field of this event.
    pub collateral_earned: OptionKindRecord,
}

const _: () = assert!(
    size_of::<Group6Record>() == if size_of::<usize>() == 4 { 48 } else { 96 }
        && align_of::<Group6Record>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

impl From<Group6<'_>> for Group6Record {
    fn from(decoded: Group6<'_>) -> Self {
        let Group6 { collateral_min, collateral_earned } = decoded;
        Self {
            collateral_min: OptionKindRecord::from(collateral_min),
            collateral_earned: OptionKindRecord::from(collateral_earned),
        }
    }
}
