//! The type `DelegateInfoRuntimeApi.get_delegates`.

use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::tuples::pallet_subtensor_rpc_info_delegate_info_delegate_nominators_item::PalletSubtensorRpcInfoDelegateInfoDelegateNominatorsItem;

use crate::sequence::Cursor;

/// The fixed C fields of the `PalletSubtensorRpcInfoDelegateInfoDelegateNominatorsItemRecord`
/// variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct PalletSubtensorRpcInfoDelegateInfoDelegateNominatorsItemRecord {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: Cursor<696>,
}

const _: () = assert!(
    size_of::<PalletSubtensorRpcInfoDelegateInfoDelegateNominatorsItemRecord>()
        == if size_of::<usize>() == 4 { 52 } else { 72 }
        && align_of::<PalletSubtensorRpcInfoDelegateInfoDelegateNominatorsItemRecord>()
            == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

impl From<PalletSubtensorRpcInfoDelegateInfoDelegateNominatorsItem<'_>>
    for PalletSubtensorRpcInfoDelegateInfoDelegateNominatorsItemRecord
{
    fn from(decoded: PalletSubtensorRpcInfoDelegateInfoDelegateNominatorsItem<'_>) -> Self {
        let PalletSubtensorRpcInfoDelegateInfoDelegateNominatorsItem { field_0, field_1 } = decoded;
        Self { field_0, field_1: Cursor::<696>::start_counted(&field_1.remaining()) }
    }
}
