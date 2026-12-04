//! The type `pallet_subtensor.rpc_info.metagraph.SelectiveMetagraph.group_4`.

use runtime_interface::registry::pallet_subtensor::rpc_info::metagraph::selective_metagraph::group_4::Group4;

use crate::registry::variants::{
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_active,
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_axons,
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_dividends,
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_emission,
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_hotkeys,
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_identities,
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_last_update,
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at,
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_pruning_score,
};

/// The fixed C fields of the `Group4Record` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Group4Record {
    /// The `bonds_moving_avg` field of this event.
    pub bonds_moving_avg: pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::OptionKindRecord,
    /// The `hotkeys` field of this event.
    pub hotkeys: pallet_subtensor_rpc_info_metagraph_selective_metagraph_hotkeys::OptionKindRecord,
    /// The `coldkeys` field of this event.
    pub coldkeys: pallet_subtensor_rpc_info_metagraph_selective_metagraph_hotkeys::OptionKindRecord,
    /// The `identities` field of this event.
    pub identities: pallet_subtensor_rpc_info_metagraph_selective_metagraph_identities::OptionKindRecord,
    /// The `axons` field of this event.
    pub axons: pallet_subtensor_rpc_info_metagraph_selective_metagraph_axons::OptionKindRecord,
    /// The `active` field of this event.
    pub active: pallet_subtensor_rpc_info_metagraph_selective_metagraph_active::OptionKindRecord,
    /// The `validator_permit` field of this event.
    pub validator_permit: pallet_subtensor_rpc_info_metagraph_selective_metagraph_active::OptionKindRecord,
    /// The `pruning_score` field of this event.
    pub pruning_score: pallet_subtensor_rpc_info_metagraph_selective_metagraph_pruning_score::OptionKindRecord,
    /// The `last_update` field of this event.
    pub last_update: pallet_subtensor_rpc_info_metagraph_selective_metagraph_last_update::OptionKindRecord,
    /// The `emission` field of this event.
    pub emission: pallet_subtensor_rpc_info_metagraph_selective_metagraph_emission::OptionKindRecord,
    /// The `dividends` field of this event.
    pub dividends: pallet_subtensor_rpc_info_metagraph_selective_metagraph_dividends::OptionKindRecord,
    /// The `incentives` field of this event.
    pub incentives: pallet_subtensor_rpc_info_metagraph_selective_metagraph_dividends::OptionKindRecord,
}

const _: () = assert!(
    size_of::<Group4Record>() == if size_of::<usize>() == 4 { 280 } else { 544 }
        && align_of::<Group4Record>() == 8,
    "the initialized payload"
);

impl From<Group4<'_>> for Group4Record {
    fn from(decoded: Group4<'_>) -> Self {
        let Group4 {
            bonds_moving_avg,
            hotkeys,
            coldkeys,
            identities,
            axons,
            active,
            validator_permit,
            pruning_score,
            last_update,
            emission,
            dividends,
            incentives,
        } = decoded;
        Self { bonds_moving_avg: pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::OptionKindRecord::from(bonds_moving_avg), hotkeys: pallet_subtensor_rpc_info_metagraph_selective_metagraph_hotkeys::OptionKindRecord::from(hotkeys), coldkeys: pallet_subtensor_rpc_info_metagraph_selective_metagraph_hotkeys::OptionKindRecord::from(coldkeys), identities: pallet_subtensor_rpc_info_metagraph_selective_metagraph_identities::OptionKindRecord::from(identities), axons: pallet_subtensor_rpc_info_metagraph_selective_metagraph_axons::OptionKindRecord::from(axons), active: pallet_subtensor_rpc_info_metagraph_selective_metagraph_active::OptionKindRecord::from(active), validator_permit: pallet_subtensor_rpc_info_metagraph_selective_metagraph_active::OptionKindRecord::from(validator_permit), pruning_score: pallet_subtensor_rpc_info_metagraph_selective_metagraph_pruning_score::OptionKindRecord::from(pruning_score), last_update: pallet_subtensor_rpc_info_metagraph_selective_metagraph_last_update::OptionKindRecord::from(last_update), emission: pallet_subtensor_rpc_info_metagraph_selective_metagraph_emission::OptionKindRecord::from(emission), dividends: pallet_subtensor_rpc_info_metagraph_selective_metagraph_dividends::OptionKindRecord::from(dividends), incentives: pallet_subtensor_rpc_info_metagraph_selective_metagraph_dividends::OptionKindRecord::from(incentives), }
    }
}
