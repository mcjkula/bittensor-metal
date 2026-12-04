//! The type `pallet_subtensor.rpc_info.metagraph.SelectiveMetagraph.group_3`.

use runtime_interface::registry::pallet_subtensor::rpc_info::metagraph::selective_metagraph::group_3::Group3;

use crate::registry::variants::{
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at,
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_registration_allowed,
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_tao_in,
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo,
};

/// The fixed C fields of the `Group3Record` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Group3Record {
    /// The `max_difficulty` field of this event.
    pub max_difficulty: pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::OptionKindRecord,
    /// The `min_burn` field of this event.
    pub min_burn: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tao_in::OptionKindRecord,
    /// The `max_burn` field of this event.
    pub max_burn: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tao_in::OptionKindRecord,
    /// The `adjustment_alpha` field of this event.
    pub adjustment_alpha: pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::OptionKindRecord,
    /// The `adjustment_interval` field of this event.
    pub adjustment_interval: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::OptionKindRecord,
    /// The `target_regs_per_interval` field of this event.
    pub target_regs_per_interval: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::OptionKindRecord,
    /// The `max_regs_per_block` field of this event.
    pub max_regs_per_block: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::OptionKindRecord,
    /// The initialized bytes before `serving_rate_limit`.
    pub padding_serving_rate_limit: [u8; 4],
    /// The `serving_rate_limit` field of this event.
    pub serving_rate_limit: pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::OptionKindRecord,
    /// The `commit_reveal_weights_enabled` field of this event.
    pub commit_reveal_weights_enabled: pallet_subtensor_rpc_info_metagraph_selective_metagraph_registration_allowed::OptionKindRecord,
    /// The initialized bytes before `commit_reveal_period`.
    pub padding_commit_reveal_period: [u8; 6],
    /// The `commit_reveal_period` field of this event.
    pub commit_reveal_period: pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::OptionKindRecord,
    /// The `liquid_alpha_enabled` field of this event.
    pub liquid_alpha_enabled: pallet_subtensor_rpc_info_metagraph_selective_metagraph_registration_allowed::OptionKindRecord,
    /// The `alpha_high` field of this event.
    pub alpha_high: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::OptionKindRecord,
    /// The `alpha_low` field of this event.
    pub alpha_low: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::OptionKindRecord,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 6],
}

const _: () = assert!(
    size_of::<Group3Record>() == 136 && align_of::<Group3Record>() == 8,
    "the initialized payload"
);

impl From<Group3> for Group3Record {
    fn from(decoded: Group3) -> Self {
        let Group3 {
            max_difficulty,
            min_burn,
            max_burn,
            adjustment_alpha,
            adjustment_interval,
            target_regs_per_interval,
            max_regs_per_block,
            serving_rate_limit,
            commit_reveal_weights_enabled,
            commit_reveal_period,
            liquid_alpha_enabled,
            alpha_high,
            alpha_low,
        } = decoded;
        Self { max_difficulty: pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::OptionKindRecord::from(max_difficulty), min_burn: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tao_in::OptionKindRecord::from(min_burn), max_burn: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tao_in::OptionKindRecord::from(max_burn), adjustment_alpha: pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::OptionKindRecord::from(adjustment_alpha), adjustment_interval: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::OptionKindRecord::from(adjustment_interval), target_regs_per_interval: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::OptionKindRecord::from(target_regs_per_interval), max_regs_per_block: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::OptionKindRecord::from(max_regs_per_block), padding_serving_rate_limit: [0; 4], serving_rate_limit: pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::OptionKindRecord::from(serving_rate_limit), commit_reveal_weights_enabled: pallet_subtensor_rpc_info_metagraph_selective_metagraph_registration_allowed::OptionKindRecord::from(commit_reveal_weights_enabled), padding_commit_reveal_period: [0; 6], commit_reveal_period: pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::OptionKindRecord::from(commit_reveal_period), liquid_alpha_enabled: pallet_subtensor_rpc_info_metagraph_selective_metagraph_registration_allowed::OptionKindRecord::from(liquid_alpha_enabled), alpha_high: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::OptionKindRecord::from(alpha_high), alpha_low: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::OptionKindRecord::from(alpha_low), padding: [0; 6], }
    }
}
