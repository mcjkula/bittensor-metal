//! The type `pallet_subtensor.rpc_info.metagraph.Metagraph.group_5`.

use crate::fixed::DecodeError;
use crate::sequence::{
    pallet_subtensor_rpc_info_metagraph_metagraph_dividends,
    pallet_subtensor_rpc_info_metagraph_metagraph_emission,
    pallet_subtensor_rpc_info_metagraph_metagraph_last_update,
    pallet_subtensor_rpc_info_metagraph_metagraph_pruning_score,
    pallet_subtensor_rpc_info_metagraph_metagraph_tao_dividends_per_hotkey,
    pallet_subtensor_rpc_info_metagraph_metagraph_tao_stake,
    pallet_subtensor_rpc_info_neuron_info_neuron_stake,
};

/// The decoded fields of `pallet_subtensor.rpc_info.metagraph.Metagraph.group_5`.
#[derive(Debug, Clone, Copy)]
pub struct Group5<'input> {
    /// The `trust` field of this event.
    pub trust: pallet_subtensor_rpc_info_metagraph_metagraph_dividends::Cursor<'input>,
    /// The `rank` field of this event.
    pub rank: pallet_subtensor_rpc_info_metagraph_metagraph_pruning_score::Cursor<'input>,
    /// The `block_at_registration` field of this event.
    pub block_at_registration:
        pallet_subtensor_rpc_info_metagraph_metagraph_last_update::Cursor<'input>,
    /// The `alpha_stake` field of this event.
    pub alpha_stake: pallet_subtensor_rpc_info_metagraph_metagraph_emission::Cursor<'input>,
    /// The `tao_stake` field of this event.
    pub tao_stake: pallet_subtensor_rpc_info_metagraph_metagraph_tao_stake::Cursor<'input>,
    /// The `total_stake` field of this event.
    pub total_stake: pallet_subtensor_rpc_info_metagraph_metagraph_tao_stake::Cursor<'input>,
    /// The `tao_dividends_per_hotkey` field of this event.
    pub tao_dividends_per_hotkey:
        pallet_subtensor_rpc_info_metagraph_metagraph_tao_dividends_per_hotkey::Cursor<'input>,
    /// The `alpha_dividends_per_hotkey` field of this event.
    pub alpha_dividends_per_hotkey:
        pallet_subtensor_rpc_info_neuron_info_neuron_stake::Cursor<'input>,
    /// The `collateral_locked` field of this event.
    pub collateral_locked: pallet_subtensor_rpc_info_metagraph_metagraph_emission::Cursor<'input>,
    /// The `collateral_min` field of this event.
    pub collateral_min: pallet_subtensor_rpc_info_metagraph_metagraph_emission::Cursor<'input>,
    /// The `collateral_earned` field of this event.
    pub collateral_earned: pallet_subtensor_rpc_info_metagraph_metagraph_emission::Cursor<'input>,
}

impl<'input> Group5<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (trust, rest) =
            pallet_subtensor_rpc_info_metagraph_metagraph_dividends::Cursor::read_event(rest)?;
        let (rank, rest) =
            pallet_subtensor_rpc_info_metagraph_metagraph_pruning_score::Cursor::read_event(rest)?;
        let (block_at_registration, rest) =
            pallet_subtensor_rpc_info_metagraph_metagraph_last_update::Cursor::read_event(rest)?;
        let (alpha_stake, rest) =
            pallet_subtensor_rpc_info_metagraph_metagraph_emission::Cursor::read_event(rest)?;
        let (tao_stake, rest) =
            pallet_subtensor_rpc_info_metagraph_metagraph_tao_stake::Cursor::read_event(rest)?;
        let (total_stake, rest) =
            pallet_subtensor_rpc_info_metagraph_metagraph_tao_stake::Cursor::read_event(rest)?;
        let (tao_dividends_per_hotkey, rest) = pallet_subtensor_rpc_info_metagraph_metagraph_tao_dividends_per_hotkey::Cursor::read_event(rest)?;
        let (alpha_dividends_per_hotkey, rest) =
            pallet_subtensor_rpc_info_neuron_info_neuron_stake::Cursor::read_event(rest)?;
        let (collateral_locked, rest) =
            pallet_subtensor_rpc_info_metagraph_metagraph_emission::Cursor::read_event(rest)?;
        let (collateral_min, rest) =
            pallet_subtensor_rpc_info_metagraph_metagraph_emission::Cursor::read_event(rest)?;
        let (collateral_earned, rest) =
            pallet_subtensor_rpc_info_metagraph_metagraph_emission::Cursor::read_event(rest)?;
        Ok((
            Self {
                trust,
                rank,
                block_at_registration,
                alpha_stake,
                tao_stake,
                total_stake,
                tao_dividends_per_hotkey,
                alpha_dividends_per_hotkey,
                collateral_locked,
                collateral_min,
                collateral_earned,
            },
            rest,
        ))
    }
}
