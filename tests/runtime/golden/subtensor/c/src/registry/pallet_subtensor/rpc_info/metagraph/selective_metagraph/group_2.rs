//! The type `pallet_subtensor.rpc_info.metagraph.SelectiveMetagraph.group_2`.

use runtime_interface::registry::pallet_subtensor::rpc_info::metagraph::selective_metagraph::group_2::Group2;

use crate::registry::variants::{
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at,
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_registration_allowed,
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_tao_in,
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo,
};

/// The fixed C fields of the `Group2Record` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Group2Record {
    /// The `weights_version` field of this event.
    pub weights_version: pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::OptionKindRecord,
    /// The `weights_rate_limit` field of this event.
    pub weights_rate_limit: pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::OptionKindRecord,
    /// The `activity_cutoff` field of this event.
    pub activity_cutoff: pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::OptionKindRecord,
    /// The `max_validators` field of this event.
    pub max_validators: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::OptionKindRecord,
    /// The `num_uids` field of this event.
    pub num_uids: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::OptionKindRecord,
    /// The `max_uids` field of this event.
    pub max_uids: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::OptionKindRecord,
    /// The initialized bytes before `burn`.
    pub padding_burn: [u8; 4],
    /// The `burn` field of this event.
    pub burn: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tao_in::OptionKindRecord,
    /// The `difficulty` field of this event.
    pub difficulty: pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::OptionKindRecord,
    /// The `registration_allowed` field of this event.
    pub registration_allowed: pallet_subtensor_rpc_info_metagraph_selective_metagraph_registration_allowed::OptionKindRecord,
    /// The `pow_registration_allowed` field of this event.
    pub pow_registration_allowed: pallet_subtensor_rpc_info_metagraph_selective_metagraph_registration_allowed::OptionKindRecord,
    /// The `immunity_period` field of this event.
    pub immunity_period: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::OptionKindRecord,
    /// The `min_difficulty` field of this event.
    pub min_difficulty: pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::OptionKindRecord,
}

const _: () = assert!(
    size_of::<Group2Record>() == 120 && align_of::<Group2Record>() == 8,
    "the initialized payload"
);

impl From<Group2> for Group2Record {
    fn from(decoded: Group2) -> Self {
        let Group2 {
            weights_version,
            weights_rate_limit,
            activity_cutoff,
            max_validators,
            num_uids,
            max_uids,
            burn,
            difficulty,
            registration_allowed,
            pow_registration_allowed,
            immunity_period,
            min_difficulty,
        } = decoded;
        Self { weights_version: pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::OptionKindRecord::from(weights_version), weights_rate_limit: pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::OptionKindRecord::from(weights_rate_limit), activity_cutoff: pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::OptionKindRecord::from(activity_cutoff), max_validators: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::OptionKindRecord::from(max_validators), num_uids: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::OptionKindRecord::from(num_uids), max_uids: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::OptionKindRecord::from(max_uids), padding_burn: [0; 4], burn: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tao_in::OptionKindRecord::from(burn), difficulty: pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::OptionKindRecord::from(difficulty), registration_allowed: pallet_subtensor_rpc_info_metagraph_selective_metagraph_registration_allowed::OptionKindRecord::from(registration_allowed), pow_registration_allowed: pallet_subtensor_rpc_info_metagraph_selective_metagraph_registration_allowed::OptionKindRecord::from(pow_registration_allowed), immunity_period: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::OptionKindRecord::from(immunity_period), min_difficulty: pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::OptionKindRecord::from(min_difficulty), }
    }
}
