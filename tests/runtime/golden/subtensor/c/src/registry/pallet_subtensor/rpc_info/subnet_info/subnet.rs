//! The type `pallet_subtensor.rpc_info.subnet_info.SubnetInfo`.

use runtime_interface::registry::pallet_subtensor::rpc_info::subnet_info::subnet::Subnet;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::sequence::compact::pallet_contracts_wasm_code_deposit::PalletContractsWasmCodeDeposit;
use runtime_interface::sequence::compact::pallet_subtensor_pallet_event_view_batch_weights_completed_field0_item::PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item;
use runtime_interface::sequence::compact::pallet_subtensor_rpc_info_neuron_info_neuron_uid::PalletSubtensorRpcInfoNeuronInfoNeuronUid;
use runtime_interface::sequence::compact::sp_weights_weight_v2_weight_ref_time::SpWeightsWeightV2WeightRefTime;

use crate::sequence::Cursor;

/// The fixed C fields of the `SubnetRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct SubnetRecord {
    /// The `netuid` field of this event.
    pub netuid: PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item,
    /// The `rho` field of this event.
    pub rho: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The `kappa` field of this event.
    pub kappa: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The initialized bytes before `difficulty`.
    pub padding_difficulty: [u8; 2],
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
    /// The initialized bytes before `blocks_since_last_step`.
    pub padding_blocks_since_last_step: [u8; 2],
    /// The `blocks_since_last_step` field of this event.
    pub blocks_since_last_step: SpWeightsWeightV2WeightRefTime,
    /// The `tempo` field of this event.
    pub tempo: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The `network_modality` field of this event.
    pub network_modality: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The initialized bytes before `network_connect`.
    pub padding_network_connect: [u8; if size_of::<usize>() == 4 { 0 } else { 4 }],
    /// The `network_connect` field of this event.
    pub network_connect: Cursor<713>,
    /// The `emission_values` field of this event.
    pub emission_values: SpWeightsWeightV2WeightRefTime,
    /// The `burn` field of this event.
    pub burn: PalletContractsWasmCodeDeposit,
    /// The `owner` field of this event.
    pub owner: AccountId32,
}

const _: () = assert!(
    size_of::<SubnetRecord>() == if size_of::<usize>() == 4 { 112 } else { 136 }
        && align_of::<SubnetRecord>() == 8,
    "the initialized payload"
);

impl From<Subnet<'_>> for SubnetRecord {
    fn from(decoded: Subnet<'_>) -> Self {
        let Subnet {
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
            emission_values,
            burn,
            owner,
        } = decoded;
        Self {
            netuid,
            rho,
            kappa,
            padding_difficulty: [0; 2],
            difficulty,
            immunity_period,
            max_allowed_validators,
            min_allowed_weights,
            max_weights_limit,
            scaling_law_power,
            subnetwork_n,
            max_allowed_uids,
            padding_blocks_since_last_step: [0; 2],
            blocks_since_last_step,
            tempo,
            network_modality,
            padding_network_connect: [0; if size_of::<usize>() == 4 { 0 } else { 4 }],
            network_connect: Cursor::<713>::start_counted(&network_connect.remaining()),
            emission_values,
            burn,
            owner,
        }
    }
}
