//! The type `pallet_subtensor.rpc_info.dynamic_info.DynamicInfo`.

use scale::compact;

use crate::fixed::DecodeError;
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::substrate_fixed::fixed_i128::FixedI128;
use crate::registry::variants::pallet_subtensor_pallet_event_view_network_registration_queued_identity::{self, OptionKind};
use crate::sequence::compact::delegate_info_runtime_api_get_delegated_item_field1_field1::DelegateInfoRuntimeApiGetDelegatedItemField1Field1;
use crate::sequence::compact::pallet_contracts_wasm_code_deposit::PalletContractsWasmCodeDeposit;
use crate::sequence::compact::pallet_subtensor_pallet_event_view_batch_weights_completed_field0_item::PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item;
use crate::sequence::compact::pallet_subtensor_rpc_info_neuron_info_neuron_uid::PalletSubtensorRpcInfoNeuronInfoNeuronUid;
use crate::sequence::compact::sp_weights_weight_v2_weight_ref_time::SpWeightsWeightV2WeightRefTime;
use crate::sequence::pallet_subtensor_rpc_info_dynamic_info_dynamic_subnet_name::Cursor;

/// The decoded fields of `pallet_subtensor.rpc_info.dynamic_info.DynamicInfo`.
#[derive(Debug, Clone, Copy)]
pub struct Dynamic<'input> {
    /// The `netuid` field of this event.
    pub netuid: PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item,
    /// The `owner_hotkey` field of this event.
    pub owner_hotkey: AccountId32,
    /// The `owner_coldkey` field of this event.
    pub owner_coldkey: AccountId32,
    /// The `subnet_name` field of this event.
    pub subnet_name: Cursor<'input>,
    /// The `token_symbol` field of this event.
    pub token_symbol: Cursor<'input>,
    /// The `tempo` field of this event.
    pub tempo: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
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
    pub subnet_identity: OptionKind<'input>,
    /// The `moving_price` field of this event.
    pub moving_price: FixedI128,
}

impl<'input> Dynamic<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (netuid, rest) =
            PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item::decode(rest)?;
        let (owner_hotkey, rest) = AccountId32::decode(rest)?;
        let (owner_coldkey, rest) = AccountId32::decode(rest)?;
        let (subnet_name, rest) = Cursor::read_event(rest)?;
        let (token_symbol, rest) = Cursor::read_event(rest)?;
        let (tempo, rest) = PalletSubtensorRpcInfoNeuronInfoNeuronUid::decode(rest)?;
        let (last_step, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
        let (blocks_since_last_step, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
        let (emission, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
        let (alpha_in, rest) = DelegateInfoRuntimeApiGetDelegatedItemField1Field1::decode(rest)?;
        let (alpha_out, rest) = DelegateInfoRuntimeApiGetDelegatedItemField1Field1::decode(rest)?;
        let (tao_in, rest) = PalletContractsWasmCodeDeposit::decode(rest)?;
        let (alpha_out_emission, rest) =
            DelegateInfoRuntimeApiGetDelegatedItemField1Field1::decode(rest)?;
        let (alpha_in_emission, rest) =
            DelegateInfoRuntimeApiGetDelegatedItemField1Field1::decode(rest)?;
        let (tao_in_emission, rest) = PalletContractsWasmCodeDeposit::decode(rest)?;
        let (pending_alpha_emission, rest) =
            DelegateInfoRuntimeApiGetDelegatedItemField1Field1::decode(rest)?;
        let (pending_root_emission, rest) = PalletContractsWasmCodeDeposit::decode(rest)?;
        let (subnet_volume, rest) = compact::decode::<u128>(rest)
            .map_err(DecodeError::Compact)
            .map(|(value, rest)| (value.to_le_bytes(), rest))?;
        let (network_registered_at, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
        let (subnet_identity, rest) =
            pallet_subtensor_pallet_event_view_network_registration_queued_identity::read(rest)?;
        let (moving_price, rest) = FixedI128::decode(rest)?;
        Ok((
            Self {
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
            },
            rest,
        ))
    }
}
