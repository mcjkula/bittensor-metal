//! The C layout `BittensorMetalNodeSubtensorPalletSubtensorRpcInfoStakeInfoStake`.

use runtime_interface::registry::pallet_subtensor::rpc_info::stake_info::stake;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::sequence::compact::delegate_info_runtime_api_get_delegated_item_field1_field1::DelegateInfoRuntimeApiGetDelegatedItemField1Field1;
use runtime_interface::sequence::compact::pallet_contracts_wasm_code_deposit::PalletContractsWasmCodeDeposit;
use runtime_interface::sequence::compact::pallet_subtensor_pallet_event_view_batch_weights_completed_field0_item::PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item;
use runtime_interface::sequence::compact::sp_weights_weight_v2_weight_ref_time::SpWeightsWeightV2WeightRefTime;

/// The frozen C layout `BittensorMetalNodeSubtensorPalletSubtensorRpcInfoStakeInfoStake`.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Stake {
    /// The decoded `hotkey` field.
    pub hotkey: AccountId32,
    /// The decoded `coldkey` field.
    pub coldkey: AccountId32,
    /// The decoded `netuid` field.
    pub netuid: PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item,
    /// The initialized gap before `stake`.
    pub padding_before_stake: [u8; 6],
    /// The decoded `stake` field.
    pub stake: DelegateInfoRuntimeApiGetDelegatedItemField1Field1,
    /// The decoded `locked` field.
    pub locked: SpWeightsWeightV2WeightRefTime,
    /// The decoded `emission` field.
    pub emission: DelegateInfoRuntimeApiGetDelegatedItemField1Field1,
    /// The decoded `tao_emission` field.
    pub tao_emission: PalletContractsWasmCodeDeposit,
    /// The decoded `drain` field.
    pub drain: SpWeightsWeightV2WeightRefTime,
    /// The decoded `is_registered` field.
    pub is_registered: u8,
    /// The initialized alignment bytes at the end of the record.
    pub tail_padding: [u8; 7],
}

const _: () = {
    assert!(
        size_of::<Stake>() == 120 && align_of::<Stake>() == 8,
        "the frozen C size and alignment"
    );
    assert!(core::mem::offset_of!(Stake, hotkey) == 0, "the frozen C offset");
    assert!(core::mem::offset_of!(Stake, coldkey) == 32, "the frozen C offset");
    assert!(core::mem::offset_of!(Stake, netuid) == 64, "the frozen C offset");
    assert!(core::mem::offset_of!(Stake, stake) == 72, "the frozen C offset");
    assert!(core::mem::offset_of!(Stake, locked) == 80, "the frozen C offset");
    assert!(core::mem::offset_of!(Stake, emission) == 88, "the frozen C offset");
    assert!(core::mem::offset_of!(Stake, tao_emission) == 96, "the frozen C offset");
    assert!(core::mem::offset_of!(Stake, drain) == 104, "the frozen C offset");
    assert!(core::mem::offset_of!(Stake, is_registered) == 112, "the frozen C offset");
};

impl From<stake::Stake> for Stake {
    fn from(value: stake::Stake) -> Self {
        Self {
            hotkey: value.hotkey,
            coldkey: value.coldkey,
            netuid: PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item {
                value: value.netuid,
            },
            padding_before_stake: [0; 6],
            stake: DelegateInfoRuntimeApiGetDelegatedItemField1Field1 { value: value.stake },
            locked: SpWeightsWeightV2WeightRefTime { value: value.locked },
            emission: DelegateInfoRuntimeApiGetDelegatedItemField1Field1 { value: value.emission },
            tao_emission: PalletContractsWasmCodeDeposit { value: value.tao_emission },
            drain: SpWeightsWeightV2WeightRefTime { value: value.drain },
            is_registered: value.is_registered,
            tail_padding: [0; 7],
        }
    }
}
