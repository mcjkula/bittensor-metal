//! The type `SubnetInfoRuntimeApi.get_all_metagraphs`.

use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::tuples::pallet_subtensor_rpc_info_metagraph_metagraph_tao_dividends_per_hotkey_item::PalletSubtensorRpcInfoMetagraphMetagraphTaoDividendsPerHotkeyItem;
use runtime_interface::sequence::compact::pallet_contracts_wasm_code_deposit::PalletContractsWasmCodeDeposit;

/// The fixed C fields of the
/// `PalletSubtensorRpcInfoMetagraphMetagraphTaoDividendsPerHotkeyItemRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct PalletSubtensorRpcInfoMetagraphMetagraphTaoDividendsPerHotkeyItemRecord {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: PalletContractsWasmCodeDeposit,
}

const _: () = assert!(
    size_of::<PalletSubtensorRpcInfoMetagraphMetagraphTaoDividendsPerHotkeyItemRecord>() == 40
        && align_of::<PalletSubtensorRpcInfoMetagraphMetagraphTaoDividendsPerHotkeyItemRecord>()
            == 8,
    "the initialized payload"
);

impl From<PalletSubtensorRpcInfoMetagraphMetagraphTaoDividendsPerHotkeyItem>
    for PalletSubtensorRpcInfoMetagraphMetagraphTaoDividendsPerHotkeyItemRecord
{
    fn from(decoded: PalletSubtensorRpcInfoMetagraphMetagraphTaoDividendsPerHotkeyItem) -> Self {
        let PalletSubtensorRpcInfoMetagraphMetagraphTaoDividendsPerHotkeyItem { field_0, field_1 } =
            decoded;
        Self { field_0, field_1 }
    }
}
