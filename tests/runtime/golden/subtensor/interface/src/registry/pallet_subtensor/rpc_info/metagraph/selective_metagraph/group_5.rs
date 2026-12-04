//! The type `pallet_subtensor.rpc_info.metagraph.SelectiveMetagraph.group_5`.

use crate::fixed::DecodeError;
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

/// The decoded fields of `pallet_subtensor.rpc_info.metagraph.SelectiveMetagraph.group_5`.
#[derive(Debug, Clone, Copy)]
pub struct Group5<'input> {
    /// The `consensus` field of this event.
    pub consensus: pallet_subtensor_rpc_info_metagraph_selective_metagraph_dividends::OptionKind<'input>,
    /// The `trust` field of this event.
    pub trust: pallet_subtensor_rpc_info_metagraph_selective_metagraph_dividends::OptionKind<'input>,
    /// The `rank` field of this event.
    pub rank: pallet_subtensor_rpc_info_metagraph_selective_metagraph_pruning_score::OptionKind<'input>,
    /// The `block_at_registration` field of this event.
    pub block_at_registration: pallet_subtensor_rpc_info_metagraph_selective_metagraph_last_update::OptionKind<'input>,
    /// The `alpha_stake` field of this event.
    pub alpha_stake: pallet_subtensor_rpc_info_metagraph_selective_metagraph_emission::OptionKind<'input>,
    /// The `tao_stake` field of this event.
    pub tao_stake: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tao_stake::OptionKind<'input>,
    /// The `total_stake` field of this event.
    pub total_stake: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tao_stake::OptionKind<'input>,
    /// The `tao_dividends_per_hotkey` field of this event.
    pub tao_dividends_per_hotkey: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tao_dividends_per_hotkey::OptionKind<'input>,
    /// The `alpha_dividends_per_hotkey` field of this event.
    pub alpha_dividends_per_hotkey: pallet_subtensor_rpc_info_metagraph_selective_metagraph_alpha_dividends_per_hotkey::OptionKind<'input>,
    /// The `validators` field of this event.
    pub validators: pallet_subtensor_rpc_info_metagraph_selective_metagraph_pruning_score::OptionKind<'input>,
    /// The `commitments` field of this event.
    pub commitments: pallet_subtensor_rpc_info_metagraph_selective_metagraph_commitments::OptionKind<'input>,
    /// The `collateral_locked` field of this event.
    pub collateral_locked: pallet_subtensor_rpc_info_metagraph_selective_metagraph_emission::OptionKind<'input>,
}

impl<'input> Group5<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (consensus, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_dividends::read(rest)?;
        let (trust, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_dividends::read(rest)?;
        let (rank, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_pruning_score::read(rest)?;
        let (block_at_registration, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_last_update::read(rest)?;
        let (alpha_stake, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_emission::read(rest)?;
        let (tao_stake, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_tao_stake::read(rest)?;
        let (total_stake, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_tao_stake::read(rest)?;
        let (tao_dividends_per_hotkey, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_tao_dividends_per_hotkey::read(
                rest,
            )?;
        let (alpha_dividends_per_hotkey, rest) = pallet_subtensor_rpc_info_metagraph_selective_metagraph_alpha_dividends_per_hotkey::read(rest)?;
        let (validators, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_pruning_score::read(rest)?;
        let (commitments, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_commitments::read(rest)?;
        let (collateral_locked, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_emission::read(rest)?;
        Ok((
            Self {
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
            },
            rest,
        ))
    }
}
