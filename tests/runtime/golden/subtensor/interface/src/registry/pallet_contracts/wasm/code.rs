//! The type `Code`.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_contracts::wasm::determinism::Determinism;
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use crate::sequence::compact::pallet_contracts_wasm_code_deposit::PalletContractsWasmCodeDeposit;
use crate::sequence::compact::sp_weights_weight_v2_weight_ref_time::SpWeightsWeightV2WeightRefTime;

/// The decoded `Code`.
#[derive(Debug, Clone, Copy)]
pub struct Code {
    /// The decoded `owner` field.
    pub owner: AccountId32,
    /// The decoded `deposit` field.
    pub deposit: TaoBalance,
    /// The decoded `refcount` field.
    pub refcount: u64,
    /// The decoded `determinism` field.
    pub determinism: Determinism,
    /// The decoded `code_len` field.
    pub code_len: u32,
}

impl Code {
    /// Reads all fields from the start of the SCALE encoding.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (decoded_owner, rest) = AccountId32::decode(rest)?;
        let (decoded_deposit, rest) = PalletContractsWasmCodeDeposit::decode(rest)?;
        let (decoded_refcount, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
        let (decoded_determinism, rest) = Determinism::read(rest)?;
        let (decoded_code_len, rest) = fixed::scalar::<u32>(rest)?;
        Ok((
            Self {
                owner: decoded_owner,
                deposit: decoded_deposit.value,
                refcount: decoded_refcount.value,
                determinism: decoded_determinism,
                code_len: decoded_code_len,
            },
            rest,
        ))
    }
}
