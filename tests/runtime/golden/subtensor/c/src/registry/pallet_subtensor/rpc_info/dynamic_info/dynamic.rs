//! The type `pallet_subtensor.rpc_info.dynamic_info.DynamicInfo`.

use runtime_interface::registry::pallet_subtensor::rpc_info::dynamic_info::dynamic::Dynamic;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::substrate_fixed::fixed_i128::FixedI128;
use runtime_interface::sequence::compact::delegate_info_runtime_api_get_delegated_item_field1_field1::DelegateInfoRuntimeApiGetDelegatedItemField1Field1;
use runtime_interface::sequence::compact::pallet_contracts_wasm_code_deposit::PalletContractsWasmCodeDeposit;
use runtime_interface::sequence::compact::pallet_subtensor_pallet_event_view_batch_weights_completed_field0_item::PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item;
use runtime_interface::sequence::compact::pallet_subtensor_rpc_info_neuron_info_neuron_uid::PalletSubtensorRpcInfoNeuronInfoNeuronUid;
use runtime_interface::sequence::compact::sp_weights_weight_v2_weight_ref_time::SpWeightsWeightV2WeightRefTime;

use crate::registry::variants::pallet_subtensor_pallet_event_view_network_registration_queued_identity::OptionKindRecord;
use crate::sequence::Cursor;

/// The fixed C fields of the `DynamicRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct DynamicRecord {
    /// The `netuid` field of this event.
    pub netuid: PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item,
    /// The `owner_hotkey` field of this event.
    pub owner_hotkey: AccountId32,
    /// The `owner_coldkey` field of this event.
    pub owner_coldkey: AccountId32,
    /// The initialized bytes before `subnet_name`.
    pub padding_subnet_name: [u8; if size_of::<usize>() == 4 { 2 } else { 6 }],
    /// The `subnet_name` field of this event.
    pub subnet_name: Cursor<727>,
    /// The `token_symbol` field of this event.
    pub token_symbol: Cursor<727>,
    /// The `tempo` field of this event.
    pub tempo: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The initialized bytes before `last_step`.
    pub padding_last_step: [u8; if size_of::<usize>() == 4 { 2 } else { 6 }],
    /// The `last_step` field of this event.
    pub last_step: SpWeightsWeightV2WeightRefTime,
    /// The `blocks_since_last_step` field of this event.
    pub blocks_since_last_step: SpWeightsWeightV2WeightRefTime,
    /// The `emission` field of this event.
    pub emission: SpWeightsWeightV2WeightRefTime,
    /// The `alpha_in` field of this event.
    pub alpha_in: DelegateInfoRuntimeApiGetDelegatedItemField1Field1,
    /// The `alpha_out` field of this event.
    pub alpha_out: DelegateInfoRuntimeApiGetDelegatedItemField1Field1,
    /// The `tao_in` field of this event.
    pub tao_in: PalletContractsWasmCodeDeposit,
    /// The `alpha_out_emission` field of this event.
    pub alpha_out_emission: DelegateInfoRuntimeApiGetDelegatedItemField1Field1,
    /// The `alpha_in_emission` field of this event.
    pub alpha_in_emission: DelegateInfoRuntimeApiGetDelegatedItemField1Field1,
    /// The `tao_in_emission` field of this event.
    pub tao_in_emission: PalletContractsWasmCodeDeposit,
    /// The `pending_alpha_emission` field of this event.
    pub pending_alpha_emission: DelegateInfoRuntimeApiGetDelegatedItemField1Field1,
    /// The `pending_root_emission` field of this event.
    pub pending_root_emission: PalletContractsWasmCodeDeposit,
    /// The `subnet_volume` field of this event.
    pub subnet_volume: [u8; 16],
    /// The `network_registered_at` field of this event.
    pub network_registered_at: SpWeightsWeightV2WeightRefTime,
    /// The `subnet_identity` field of this event.
    pub subnet_identity: OptionKindRecord,
    /// The `moving_price` field of this event.
    pub moving_price: FixedI128,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 4 } else { 0 }],
}

const _: () = assert!(
    size_of::<DynamicRecord>() == if size_of::<usize>() == 4 { 408 } else { 616 }
        && align_of::<DynamicRecord>() == 8,
    "the initialized payload"
);

impl From<Dynamic<'_>> for DynamicRecord {
    fn from(decoded: Dynamic<'_>) -> Self {
        let Dynamic {
            netuid,
            owner_hotkey,
            owner_coldkey,
            subnet_name,
            token_symbol,
            tempo,
            last_step,
            blocks_since_last_step,
            emission,
            alpha_in,
            alpha_out,
            tao_in,
            alpha_out_emission,
            alpha_in_emission,
            tao_in_emission,
            pending_alpha_emission,
            pending_root_emission,
            subnet_volume,
            network_registered_at,
            subnet_identity,
            moving_price,
        } = decoded;
        Self {
            netuid,
            owner_hotkey,
            owner_coldkey,
            padding_subnet_name: [0; if size_of::<usize>() == 4 { 2 } else { 6 }],
            subnet_name: Cursor::<727>::start_counted(&subnet_name.remaining()),
            token_symbol: Cursor::<727>::start_counted(&token_symbol.remaining()),
            tempo,
            padding_last_step: [0; if size_of::<usize>() == 4 { 2 } else { 6 }],
            last_step,
            blocks_since_last_step,
            emission,
            alpha_in,
            alpha_out,
            tao_in,
            alpha_out_emission,
            alpha_in_emission,
            tao_in_emission,
            pending_alpha_emission,
            pending_root_emission,
            subnet_volume,
            network_registered_at,
            subnet_identity: OptionKindRecord::from(subnet_identity),
            moving_price,
            padding: [0; if size_of::<usize>() == 4 { 4 } else { 0 }],
        }
    }
}
