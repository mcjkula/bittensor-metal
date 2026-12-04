//! The type `pallet_subtensor.rpc_info.metagraph.Metagraph.group_0`.

use crate::fixed::DecodeError;
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::variants::pallet_subtensor_pallet_event_view_network_registration_queued_identity::{self, OptionKind};
use crate::sequence::compact::pallet_subtensor_pallet_event_view_batch_weights_completed_field0_item::PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item;
use crate::sequence::compact::pallet_subtensor_rpc_info_neuron_info_neuron_uid::PalletSubtensorRpcInfoNeuronInfoNeuronUid;
use crate::sequence::compact::sp_weights_weight_v2_weight_ref_time::SpWeightsWeightV2WeightRefTime;
use crate::sequence::pallet_subtensor_rpc_info_dynamic_info_dynamic_subnet_name::Cursor;

/// The decoded fields of `pallet_subtensor.rpc_info.metagraph.Metagraph.group_0`.
#[derive(Debug, Clone, Copy)]
pub struct Group0<'input> {
    /// The `netuid` field of this event.
    pub netuid: PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item,
    /// The `name` field of this event.
    pub name: Cursor<'input>,
    /// The `symbol` field of this event.
    pub symbol: Cursor<'input>,
    /// The `identity` field of this event.
    pub identity: OptionKind<'input>,
    /// The `network_registered_at` field of this event.
    pub network_registered_at: SpWeightsWeightV2WeightRefTime,
    /// The `owner_hotkey` field of this event.
    pub owner_hotkey: AccountId32,
    /// The `owner_coldkey` field of this event.
    pub owner_coldkey: AccountId32,
    /// The `block` field of this event.
    pub block: SpWeightsWeightV2WeightRefTime,
    /// The `tempo` field of this event.
    pub tempo: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The `last_step` field of this event.
    pub last_step: SpWeightsWeightV2WeightRefTime,
    /// The `blocks_since_last_step` field of this event.
    pub blocks_since_last_step: SpWeightsWeightV2WeightRefTime,
    /// The `subnet_emission` field of this event.
    pub subnet_emission: SpWeightsWeightV2WeightRefTime,
}

impl<'input> Group0<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (netuid, rest) =
            PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item::decode(rest)?;
        let (name, rest) = Cursor::read_event(rest)?;
        let (symbol, rest) = Cursor::read_event(rest)?;
        let (identity, rest) =
            pallet_subtensor_pallet_event_view_network_registration_queued_identity::read(rest)?;
        let (network_registered_at, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
        let (owner_hotkey, rest) = AccountId32::decode(rest)?;
        let (owner_coldkey, rest) = AccountId32::decode(rest)?;
        let (block, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
        let (tempo, rest) = PalletSubtensorRpcInfoNeuronInfoNeuronUid::decode(rest)?;
        let (last_step, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
        let (blocks_since_last_step, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
        let (subnet_emission, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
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
