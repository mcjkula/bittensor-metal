//! The type `pallet_subtensor.rpc_info.show_subnet.SubnetState`.

use crate::fixed::DecodeError;
use crate::sequence::compact::pallet_subtensor_pallet_event_view_batch_weights_completed_field0_item::PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item;
use crate::sequence::{pallet_subtensor_rpc_info_metagraph_metagraph_dividends, pallet_subtensor_rpc_info_metagraph_metagraph_emission, pallet_subtensor_rpc_info_metagraph_metagraph_last_update, pallet_subtensor_rpc_info_metagraph_metagraph_pruning_score, pallet_subtensor_rpc_info_metagraph_metagraph_tao_stake, pallet_subtensor_rpc_info_show_subnet_subnet_emission_history, subtensor_module_active, subtensor_module_staking_hotkeys};

/// The decoded fields of `pallet_subtensor.rpc_info.show_subnet.SubnetState`.
#[derive(Debug, Clone, Copy)]
pub struct Subnet<'input> {
    /// The `netuid` field of this event.
    pub netuid: PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item,
    /// The `hotkeys` field of this event.
    pub hotkeys: subtensor_module_staking_hotkeys::Cursor<'input>,
    /// The `coldkeys` field of this event.
    pub coldkeys: subtensor_module_staking_hotkeys::Cursor<'input>,
    /// The `active` field of this event.
    pub active: subtensor_module_active::Cursor<'input>,
    /// The `validator_permit` field of this event.
    pub validator_permit: subtensor_module_active::Cursor<'input>,
    /// The `pruning_score` field of this event.
    pub pruning_score: pallet_subtensor_rpc_info_metagraph_metagraph_pruning_score::Cursor<'input>,
    /// The `last_update` field of this event.
    pub last_update: pallet_subtensor_rpc_info_metagraph_metagraph_last_update::Cursor<'input>,
    /// The `emission` field of this event.
    pub emission: pallet_subtensor_rpc_info_metagraph_metagraph_emission::Cursor<'input>,
    /// The `dividends` field of this event.
    pub dividends: pallet_subtensor_rpc_info_metagraph_metagraph_dividends::Cursor<'input>,
    /// The `incentives` field of this event.
    pub incentives: pallet_subtensor_rpc_info_metagraph_metagraph_dividends::Cursor<'input>,
    /// The `consensus` field of this event.
    pub consensus: pallet_subtensor_rpc_info_metagraph_metagraph_dividends::Cursor<'input>,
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
    /// The `emission_history` field of this event.
    pub emission_history:
        pallet_subtensor_rpc_info_show_subnet_subnet_emission_history::Cursor<'input>,
}

impl<'input> Subnet<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (netuid, rest) =
            PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item::decode(rest)?;
        let (hotkeys, rest) = subtensor_module_staking_hotkeys::Cursor::read_event(rest)?;
        let (coldkeys, rest) = subtensor_module_staking_hotkeys::Cursor::read_event(rest)?;
        let (active, rest) = subtensor_module_active::Cursor::read_event(rest)?;
        let (validator_permit, rest) = subtensor_module_active::Cursor::read_event(rest)?;
        let (pruning_score, rest) =
            pallet_subtensor_rpc_info_metagraph_metagraph_pruning_score::Cursor::read_event(rest)?;
        let (last_update, rest) =
            pallet_subtensor_rpc_info_metagraph_metagraph_last_update::Cursor::read_event(rest)?;
        let (emission, rest) =
            pallet_subtensor_rpc_info_metagraph_metagraph_emission::Cursor::read_event(rest)?;
        let (dividends, rest) =
            pallet_subtensor_rpc_info_metagraph_metagraph_dividends::Cursor::read_event(rest)?;
        let (incentives, rest) =
            pallet_subtensor_rpc_info_metagraph_metagraph_dividends::Cursor::read_event(rest)?;
        let (consensus, rest) =
            pallet_subtensor_rpc_info_metagraph_metagraph_dividends::Cursor::read_event(rest)?;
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
        let (emission_history, rest) =
            pallet_subtensor_rpc_info_show_subnet_subnet_emission_history::Cursor::read_event(
                rest,
            )?;
        Ok((
            Self {
                netuid,
                hotkeys,
                coldkeys,
                active,
                validator_permit,
                pruning_score,
                last_update,
                emission,
                dividends,
                incentives,
                consensus,
                trust,
                rank,
                block_at_registration,
                alpha_stake,
                tao_stake,
                total_stake,
                emission_history,
            },
            rest,
        ))
    }
}
