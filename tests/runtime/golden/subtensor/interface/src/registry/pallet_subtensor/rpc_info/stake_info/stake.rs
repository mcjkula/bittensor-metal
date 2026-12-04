//! The type `Stake`.

use crate::fixed::{self, DecodeError};
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::currency::alpha_balance::AlphaBalance;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;
use crate::sequence::compact::delegate_info_runtime_api_get_delegated_item_field1_field1::DelegateInfoRuntimeApiGetDelegatedItemField1Field1;
use crate::sequence::compact::pallet_contracts_wasm_code_deposit::PalletContractsWasmCodeDeposit;
use crate::sequence::compact::pallet_subtensor_pallet_event_view_batch_weights_completed_field0_item::PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item;
use crate::sequence::compact::sp_weights_weight_v2_weight_ref_time::SpWeightsWeightV2WeightRefTime;

/// The decoded `Stake`.
#[derive(Debug, Clone, Copy)]
pub struct Stake {
    /// The decoded `hotkey` field.
    pub hotkey: AccountId32,
    /// The decoded `coldkey` field.
    pub coldkey: AccountId32,
    /// The decoded `netuid` field.
    pub netuid: NetUid,
    /// The decoded `stake` field.
    pub stake: AlphaBalance,
    /// The decoded `locked` field.
    pub locked: u64,
    /// The decoded `emission` field.
    pub emission: AlphaBalance,
    /// The decoded `tao_emission` field.
    pub tao_emission: TaoBalance,
    /// The decoded `drain` field.
    pub drain: u64,
    /// The decoded `is_registered` field.
    pub is_registered: u8,
}

impl Stake {
    /// Reads all fields from the start of the SCALE encoding.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (decoded_hotkey, rest) = AccountId32::decode(rest)?;
        let (decoded_coldkey, rest) = AccountId32::decode(rest)?;
        let (decoded_netuid, rest) =
            PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item::decode(rest)?;
        let (decoded_stake, rest) =
            DelegateInfoRuntimeApiGetDelegatedItemField1Field1::decode(rest)?;
        let (decoded_locked, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
        let (decoded_emission, rest) =
            DelegateInfoRuntimeApiGetDelegatedItemField1Field1::decode(rest)?;
        let (decoded_tao_emission, rest) = PalletContractsWasmCodeDeposit::decode(rest)?;
        let (decoded_drain, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
        let (decoded_is_registered, rest) = fixed::boolean(rest)?;
        Ok((
            Self {
                hotkey: decoded_hotkey,
                coldkey: decoded_coldkey,
                netuid: decoded_netuid.value,
                stake: decoded_stake.value,
                locked: decoded_locked.value,
                emission: decoded_emission.value,
                tao_emission: decoded_tao_emission.value,
                drain: decoded_drain.value,
                is_registered: decoded_is_registered,
            },
            rest,
        ))
    }
}
