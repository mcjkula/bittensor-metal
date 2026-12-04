//! The type `DelegateInfoRuntimeApi.get_delegates`.

use runtime_interface::registry::tuples::pallet_subtensor_rpc_info_delegate_info_delegate_nominators_item_field1_item::PalletSubtensorRpcInfoDelegateInfoDelegateNominatorsItemField1Item;
use runtime_interface::sequence::compact::pallet_subtensor_pallet_event_view_batch_weights_completed_field0_item::PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item;
use runtime_interface::sequence::compact::sp_weights_weight_v2_weight_ref_time::SpWeightsWeightV2WeightRefTime;

/// The fixed C fields of the
/// `PalletSubtensorRpcInfoDelegateInfoDelegateNominatorsItemField1ItemRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct PalletSubtensorRpcInfoDelegateInfoDelegateNominatorsItemField1ItemRecord {
    /// The `field_0` field of this event.
    pub field_0: PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item,
    /// The initialized bytes before `field_1`.
    pub padding_field_1: [u8; 6],
    /// The `field_1` field of this event.
    pub field_1: SpWeightsWeightV2WeightRefTime,
}

const _: () = assert!(
    size_of::<PalletSubtensorRpcInfoDelegateInfoDelegateNominatorsItemField1ItemRecord>() == 16
        && align_of::<PalletSubtensorRpcInfoDelegateInfoDelegateNominatorsItemField1ItemRecord>()
            == 8,
    "the initialized payload"
);

impl From<PalletSubtensorRpcInfoDelegateInfoDelegateNominatorsItemField1Item>
    for PalletSubtensorRpcInfoDelegateInfoDelegateNominatorsItemField1ItemRecord
{
    fn from(decoded: PalletSubtensorRpcInfoDelegateInfoDelegateNominatorsItemField1Item) -> Self {
        let PalletSubtensorRpcInfoDelegateInfoDelegateNominatorsItemField1Item { field_0, field_1 } =
            decoded;
        Self { field_0, padding_field_1: [0; 6], field_1 }
    }
}
