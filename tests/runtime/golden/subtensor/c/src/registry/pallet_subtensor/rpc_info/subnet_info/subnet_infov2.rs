//! The type `pallet_subtensor.rpc_info.subnet_info.SubnetInfov2`.

use runtime_interface::registry::pallet_subtensor::rpc_info::subnet_info::subnet_infov2::SubnetInfov2;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::sequence::compact::pallet_contracts_wasm_code_deposit::PalletContractsWasmCodeDeposit;
use runtime_interface::sequence::compact::pallet_subtensor_pallet_event_view_batch_weights_completed_field0_item::PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item;
use runtime_interface::sequence::compact::pallet_subtensor_rpc_info_neuron_info_neuron_uid::PalletSubtensorRpcInfoNeuronInfoNeuronUid;
use runtime_interface::sequence::compact::sp_weights_weight_v2_weight_ref_time::SpWeightsWeightV2WeightRefTime;

use crate::registry::variants::pallet_subtensor_pallet_event_view_network_registration_queued_identity::OptionKindRecord;
use crate::sequence::Cursor;

/// The fixed C fields of the `SubnetInfov2Record` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct SubnetInfov2Record {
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
    /// The `emission_value` field of this event.
    pub emission_value: SpWeightsWeightV2WeightRefTime,
    /// The `burn` field of this event.
    pub burn: PalletContractsWasmCodeDeposit,
    /// The `owner` field of this event.
    pub owner: AccountId32,
    /// The `identity` field of this event.
    pub identity: OptionKindRecord,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 4 } else { 0 }],
}

const _: () = assert!(
    size_of::<SubnetInfov2Record>() == if size_of::<usize>() == 4 { 280 } else { 464 }
        && align_of::<SubnetInfov2Record>() == 8,
    "the initialized payload"
);

impl From<SubnetInfov2<'_>> for SubnetInfov2Record {
    fn from(decoded: SubnetInfov2<'_>) -> Self {
        let SubnetInfov2 {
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
            emission_value,
            burn,
            owner,
            identity: OptionKindRecord::from(identity),
            padding: [0; if size_of::<usize>() == 4 { 4 } else { 0 }],
        }
    }
}
