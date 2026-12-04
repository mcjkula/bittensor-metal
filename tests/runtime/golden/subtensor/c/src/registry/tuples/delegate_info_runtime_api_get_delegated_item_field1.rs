//! The type `DelegateInfoRuntimeApi.get_delegated`.

use runtime_interface::registry::tuples::delegate_info_runtime_api_get_delegated_item_field1::DelegateInfoRuntimeApiGetDelegatedItemField1;
use runtime_interface::sequence::compact::delegate_info_runtime_api_get_delegated_item_field1_field1::DelegateInfoRuntimeApiGetDelegatedItemField1Field1;
use runtime_interface::sequence::compact::pallet_subtensor_pallet_event_view_batch_weights_completed_field0_item::PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item;

/// The fixed C fields of the `DelegateInfoRuntimeApiGetDelegatedItemField1Record` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct DelegateInfoRuntimeApiGetDelegatedItemField1Record {
    /// The `field_0` field of this event.
    pub field_0: PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item,
    /// The initialized bytes before `field_1`.
    pub padding_field_1: [u8; 6],
    /// The `field_1` field of this event.
    pub field_1: DelegateInfoRuntimeApiGetDelegatedItemField1Field1,
}

const _: () = assert!(
    size_of::<DelegateInfoRuntimeApiGetDelegatedItemField1Record>() == 16
        && align_of::<DelegateInfoRuntimeApiGetDelegatedItemField1Record>() == 8,
    "the initialized payload"
);

impl From<DelegateInfoRuntimeApiGetDelegatedItemField1>
    for DelegateInfoRuntimeApiGetDelegatedItemField1Record
{
    fn from(decoded: DelegateInfoRuntimeApiGetDelegatedItemField1) -> Self {
        let DelegateInfoRuntimeApiGetDelegatedItemField1 { field_0, field_1 } = decoded;
        Self { field_0, padding_field_1: [0; 6], field_1 }
    }
}
