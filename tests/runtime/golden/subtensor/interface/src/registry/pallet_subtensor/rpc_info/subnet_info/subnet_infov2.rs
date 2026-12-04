//! The type `pallet_subtensor.rpc_info.subnet_info.SubnetInfov2`.

use crate::fixed::DecodeError;
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::variants::pallet_subtensor_pallet_event_view_network_registration_queued_identity::{self, OptionKind};
use crate::sequence::compact::pallet_contracts_wasm_code_deposit::PalletContractsWasmCodeDeposit;
use crate::sequence::compact::pallet_subtensor_pallet_event_view_batch_weights_completed_field0_item::PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item;
use crate::sequence::compact::pallet_subtensor_rpc_info_neuron_info_neuron_uid::PalletSubtensorRpcInfoNeuronInfoNeuronUid;
use crate::sequence::compact::sp_weights_weight_v2_weight_ref_time::SpWeightsWeightV2WeightRefTime;
use crate::sequence::pallet_subtensor_rpc_info_subnet_info_subnet_network_connect::Cursor;

/// The decoded fields of `pallet_subtensor.rpc_info.subnet_info.SubnetInfov2`.
#[derive(Debug, Clone, Copy)]
pub struct SubnetInfov2<'input> {
    /// The `netuid` field of this event.
    pub netuid: PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item,
    /// The `rho` field of this event.
    pub rho: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The `kappa` field of this event.
    pub kappa: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The `difficulty` field of this event.
    pub difficulty: SpWeightsWeightV2WeightRefTime,
    /// The `immunity_period` field of this event.
    pub immunity_period: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The `max_allowed_validators` field of this event.
    pub max_allowed_validators: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The `min_allowed_weights` field of this event.
    pub min_allowed_weights: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The `max_weights_limit` field of this event.
    pub max_weights_limit: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The `scaling_law_power` field of this event.
    pub scaling_law_power: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The `subnetwork_n` field of this event.
    pub subnetwork_n: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The `max_allowed_uids` field of this event.
    pub max_allowed_uids: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The `blocks_since_last_step` field of this event.
    pub blocks_since_last_step: SpWeightsWeightV2WeightRefTime,
    /// The `tempo` field of this event.
    pub tempo: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The `network_modality` field of this event.
    pub network_modality: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The `network_connect` field of this event.
    pub network_connect: Cursor<'input>,
    /// The `emission_value` field of this event.
    pub emission_value: SpWeightsWeightV2WeightRefTime,
    /// The `burn` field of this event.
    pub burn: PalletContractsWasmCodeDeposit,
    /// The `owner` field of this event.
    pub owner: AccountId32,
    /// The `identity` field of this event.
    pub identity: OptionKind<'input>,
}

impl<'input> SubnetInfov2<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (netuid, rest) =
            PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item::decode(rest)?;
        let (rho, rest) = PalletSubtensorRpcInfoNeuronInfoNeuronUid::decode(rest)?;
        let (kappa, rest) = PalletSubtensorRpcInfoNeuronInfoNeuronUid::decode(rest)?;
        let (difficulty, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
        let (immunity_period, rest) = PalletSubtensorRpcInfoNeuronInfoNeuronUid::decode(rest)?;
        let (max_allowed_validators, rest) =
            PalletSubtensorRpcInfoNeuronInfoNeuronUid::decode(rest)?;
        let (min_allowed_weights, rest) = PalletSubtensorRpcInfoNeuronInfoNeuronUid::decode(rest)?;
        let (max_weights_limit, rest) = PalletSubtensorRpcInfoNeuronInfoNeuronUid::decode(rest)?;
        let (scaling_law_power, rest) = PalletSubtensorRpcInfoNeuronInfoNeuronUid::decode(rest)?;
        let (subnetwork_n, rest) = PalletSubtensorRpcInfoNeuronInfoNeuronUid::decode(rest)?;
        let (max_allowed_uids, rest) = PalletSubtensorRpcInfoNeuronInfoNeuronUid::decode(rest)?;
        let (blocks_since_last_step, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
        let (tempo, rest) = PalletSubtensorRpcInfoNeuronInfoNeuronUid::decode(rest)?;
        let (network_modality, rest) = PalletSubtensorRpcInfoNeuronInfoNeuronUid::decode(rest)?;
        let (network_connect, rest) = Cursor::read_event(rest)?;
        let (emission_value, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
        let (burn, rest) = PalletContractsWasmCodeDeposit::decode(rest)?;
        let (owner, rest) = AccountId32::decode(rest)?;
        let (identity, rest) =
            pallet_subtensor_pallet_event_view_network_registration_queued_identity::read(rest)?;
        Ok((
            Self {
                netuid,
                rho,
                kappa,
                difficulty,
                immunity_period,
                max_allowed_validators,
                min_allowed_weights,
                max_weights_limit,
                scaling_law_power,
                subnetwork_n,
                max_allowed_uids,
                blocks_since_last_step,
                tempo,
                network_modality,
                network_connect,
                emission_value,
                burn,
                owner,
                identity,
            },
            rest,
        ))
    }
}
