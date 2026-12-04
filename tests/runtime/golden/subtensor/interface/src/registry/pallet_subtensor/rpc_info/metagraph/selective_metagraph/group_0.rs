//! The type `pallet_subtensor.rpc_info.metagraph.SelectiveMetagraph.group_0`.

use crate::fixed::DecodeError;
use crate::registry::sp_core::crypto::account_id32::{self, AccountId32};
use crate::registry::variants::{pallet_subtensor_rpc_info_metagraph_selective_metagraph_identity, pallet_subtensor_rpc_info_metagraph_selective_metagraph_name, pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at, pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo};
use crate::sequence::compact::pallet_subtensor_pallet_event_view_batch_weights_completed_field0_item::PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item;

/// The decoded fields of `pallet_subtensor.rpc_info.metagraph.SelectiveMetagraph.group_0`.
#[derive(Debug, Clone, Copy)]
pub struct Group0<'input> {
    /// The `netuid` field of this event.
    pub netuid: PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item,
    /// The `name` field of this event.
    pub name: pallet_subtensor_rpc_info_metagraph_selective_metagraph_name::OptionKind<'input>,
    /// The `symbol` field of this event.
    pub symbol: pallet_subtensor_rpc_info_metagraph_selective_metagraph_name::OptionKind<'input>,
    /// The `identity` field of this event.
    pub identity:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_identity::OptionKind<'input>,
    /// The `network_registered_at` field of this event.
    pub network_registered_at:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::OptionKind,
    /// The `owner_hotkey` field of this event.
    pub owner_hotkey: Option<AccountId32>,
    /// The `owner_coldkey` field of this event.
    pub owner_coldkey: Option<AccountId32>,
    /// The `block` field of this event.
    pub block:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::OptionKind,
    /// The `tempo` field of this event.
    pub tempo: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::OptionKind,
    /// The `last_step` field of this event.
    pub last_step:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::OptionKind,
    /// The `blocks_since_last_step` field of this event.
    pub blocks_since_last_step:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::OptionKind,
    /// The `subnet_emission` field of this event.
    pub subnet_emission:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::OptionKind,
}

impl<'input> Group0<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (netuid, rest) =
            PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item::decode(rest)?;
        let (name, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_name::read(rest)?;
        let (symbol, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_name::read(rest)?;
        let (identity, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_identity::read(rest)?;
        let (network_registered_at, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::read(
                rest,
            )?;
        let (owner_hotkey, rest) = account_id32::read_optional(rest)?;
        let (owner_coldkey, rest) = account_id32::read_optional(rest)?;
        let (block, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::read(
                rest,
            )?;
        let (tempo, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::read(rest)?;
        let (last_step, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::read(
                rest,
            )?;
        let (blocks_since_last_step, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::read(
                rest,
            )?;
        let (subnet_emission, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_network_registered_at::read(
                rest,
            )?;
        Ok((
            Self {
                netuid,
                name,
                symbol,
                identity,
                network_registered_at,
                owner_hotkey,
                owner_coldkey,
                block,
                tempo,
                last_step,
                blocks_since_last_step,
                subnet_emission,
            },
            rest,
        ))
    }
}
