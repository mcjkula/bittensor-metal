//! The C layout `BittensorMetalNodeSubtensorPalletContractsWasmCode`.

use runtime_interface::registry::pallet_contracts::wasm::code;
use runtime_interface::registry::pallet_contracts::wasm::determinism::Determinism;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::sequence::compact::pallet_contracts_wasm_code_deposit::PalletContractsWasmCodeDeposit;
use runtime_interface::sequence::compact::sp_weights_weight_v2_weight_ref_time::SpWeightsWeightV2WeightRefTime;

/// The frozen C layout `BittensorMetalNodeSubtensorPalletContractsWasmCode`.
#[repr(C)]
pub struct Code {
    /// The decoded `owner` field.
    pub owner: AccountId32,
    /// The decoded `deposit` field.
    pub deposit: PalletContractsWasmCodeDeposit,
    /// The decoded `refcount` field.
    pub refcount: SpWeightsWeightV2WeightRefTime,
    /// The decoded `determinism` field.
    pub determinism: u8,
    /// The initialized gap before `code_len`.
    pub padding_before_code_len: [u8; 3],
    /// The decoded `code_len` field.
    pub code_len: u32,
}

const _: () = {
    assert!(size_of::<Code>() == 56 && align_of::<Code>() == 8, "the frozen C size and alignment");
    assert!(core::mem::offset_of!(Code, owner) == 0, "the frozen C offset");
    assert!(core::mem::offset_of!(Code, deposit) == 32, "the frozen C offset");
    assert!(core::mem::offset_of!(Code, refcount) == 40, "the frozen C offset");
    assert!(core::mem::offset_of!(Code, determinism) == 48, "the frozen C offset");
    assert!(core::mem::offset_of!(Code, code_len) == 52, "the frozen C offset");
};

impl From<code::Code> for Code {
    fn from(value: code::Code) -> Self {
        Self {
            owner: value.owner,
            deposit: PalletContractsWasmCodeDeposit { value: value.deposit },
            refcount: SpWeightsWeightV2WeightRefTime { value: value.refcount },
            determinism: match value.determinism {
                Determinism::Enforced => 0,
                Determinism::Relaxed => 1,
            },
            padding_before_code_len: [0; 3],
            code_len: value.code_len,
        }
    }
}
