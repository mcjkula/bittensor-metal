//! The type `DelegateInfoRuntimeApi.get_delegated`.

use crate::fixed::DecodeError;
use crate::sequence::compact::delegate_info_runtime_api_get_delegated_item_field1_field1::DelegateInfoRuntimeApiGetDelegatedItemField1Field1;
use crate::sequence::compact::pallet_subtensor_pallet_event_view_batch_weights_completed_field0_item::PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item;

/// The decoded fields of `DelegateInfoRuntimeApi.get_delegated`.
#[derive(Debug, Clone, Copy)]
pub struct DelegateInfoRuntimeApiGetDelegatedItemField1 {
    /// The `field_0` field of this event.
    pub field_0: PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item,
    /// The `field_1` field of this event.
    pub field_1: DelegateInfoRuntimeApiGetDelegatedItemField1Field1,
}

impl DelegateInfoRuntimeApiGetDelegatedItemField1 {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (field_0, rest) =
            PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item::decode(rest)?;
        let (field_1, rest) = DelegateInfoRuntimeApiGetDelegatedItemField1Field1::decode(rest)?;
        Ok((Self { field_0, field_1 }, rest))
    }
}
