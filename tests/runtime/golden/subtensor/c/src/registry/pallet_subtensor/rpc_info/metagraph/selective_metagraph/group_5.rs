//! The type `pallet_subtensor.rpc_info.metagraph.SelectiveMetagraph.group_5`.

use runtime_interface::registry::pallet_subtensor::rpc_info::metagraph::selective_metagraph::group_5::Group5;

use crate::registry::variants::{
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_alpha_dividends_per_hotkey,
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_commitments,
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_dividends,
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_emission,
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_last_update,
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_pruning_score,
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_tao_dividends_per_hotkey,
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_tao_stake,
};

/// The fixed C fields of the `Group5Record` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Group5Record {
    /// The `consensus` field of this event.
    pub consensus: pallet_subtensor_rpc_info_metagraph_selective_metagraph_dividends::OptionKindRecord,
    /// The `trust` field of this event.
    pub trust: pallet_subtensor_rpc_info_metagraph_selective_metagraph_dividends::OptionKindRecord,
    /// The `rank` field of this event.
    pub rank: pallet_subtensor_rpc_info_metagraph_selective_metagraph_pruning_score::OptionKindRecord,
    /// The `block_at_registration` field of this event.
    pub block_at_registration: pallet_subtensor_rpc_info_metagraph_selective_metagraph_last_update::OptionKindRecord,
    /// The `alpha_stake` field of this event.
    pub alpha_stake: pallet_subtensor_rpc_info_metagraph_selective_metagraph_emission::OptionKindRecord,
    /// The `tao_stake` field of this event.
    pub tao_stake: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tao_stake::OptionKindRecord,
    /// The `total_stake` field of this event.
    pub total_stake: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tao_stake::OptionKindRecord,
    /// The `tao_dividends_per_hotkey` field of this event.
    pub tao_dividends_per_hotkey: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tao_dividends_per_hotkey::OptionKindRecord,
    /// The `alpha_dividends_per_hotkey` field of this event.
    pub alpha_dividends_per_hotkey: pallet_subtensor_rpc_info_metagraph_selective_metagraph_alpha_dividends_per_hotkey::OptionKindRecord,
    /// The `validators` field of this event.
    pub validators: pallet_subtensor_rpc_info_metagraph_selective_metagraph_pruning_score::OptionKindRecord,
    /// The `commitments` field of this event.
    pub commitments: pallet_subtensor_rpc_info_metagraph_selective_metagraph_commitments::OptionKindRecord,
    /// The `collateral_locked` field of this event.
    pub collateral_locked: pallet_subtensor_rpc_info_metagraph_selective_metagraph_emission::OptionKindRecord,
}

const _: () = assert!(
    size_of::<Group5Record>() == if size_of::<usize>() == 4 { 288 } else { 576 }
        && align_of::<Group5Record>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

impl From<Group5<'_>> for Group5Record {
    fn from(decoded: Group5<'_>) -> Self {
        let Group5 {
            consensus,
            trust,
            rank,
            block_at_registration,
            alpha_stake,
            tao_stake,
            total_stake,
            tao_dividends_per_hotkey,
            alpha_dividends_per_hotkey,
            validators,
            commitments,
            collateral_locked,
        } = decoded;
        Self { consensus: pallet_subtensor_rpc_info_metagraph_selective_metagraph_dividends::OptionKindRecord::from(consensus), trust: pallet_subtensor_rpc_info_metagraph_selective_metagraph_dividends::OptionKindRecord::from(trust), rank: pallet_subtensor_rpc_info_metagraph_selective_metagraph_pruning_score::OptionKindRecord::from(rank), block_at_registration: pallet_subtensor_rpc_info_metagraph_selective_metagraph_last_update::OptionKindRecord::from(block_at_registration), alpha_stake: pallet_subtensor_rpc_info_metagraph_selective_metagraph_emission::OptionKindRecord::from(alpha_stake), tao_stake: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tao_stake::OptionKindRecord::from(tao_stake), total_stake: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tao_stake::OptionKindRecord::from(total_stake), tao_dividends_per_hotkey: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tao_dividends_per_hotkey::OptionKindRecord::from(tao_dividends_per_hotkey), alpha_dividends_per_hotkey: pallet_subtensor_rpc_info_metagraph_selective_metagraph_alpha_dividends_per_hotkey::OptionKindRecord::from(alpha_dividends_per_hotkey), validators: pallet_subtensor_rpc_info_metagraph_selective_metagraph_pruning_score::OptionKindRecord::from(validators), commitments: pallet_subtensor_rpc_info_metagraph_selective_metagraph_commitments::OptionKindRecord::from(commitments), collateral_locked: pallet_subtensor_rpc_info_metagraph_selective_metagraph_emission::OptionKindRecord::from(collateral_locked), }
    }
}
