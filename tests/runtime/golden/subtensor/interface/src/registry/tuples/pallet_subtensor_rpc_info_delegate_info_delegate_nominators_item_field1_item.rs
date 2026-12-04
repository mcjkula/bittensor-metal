//! The type `DelegateInfoRuntimeApi.get_delegates`.

use crate::fixed::DecodeError;
use crate::sequence::compact::pallet_subtensor_pallet_event_view_batch_weights_completed_field0_item::PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item;
use crate::sequence::compact::sp_weights_weight_v2_weight_ref_time::SpWeightsWeightV2WeightRefTime;

/// The decoded fields of `DelegateInfoRuntimeApi.get_delegates`.
#[derive(Debug, Clone, Copy)]
pub struct PalletSubtensorRpcInfoDelegateInfoDelegateNominatorsItemField1Item {
    /// The `field_0` field of this event.
    pub field_0: PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item,
    /// The `field_1` field of this event.
    pub field_1: SpWeightsWeightV2WeightRefTime,
}

impl PalletSubtensorRpcInfoDelegateInfoDelegateNominatorsItemField1Item {
    /// Reads the fields of this composite in SCALE order.
    pub fn read(rest: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (field_0, rest) =
            PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item::decode(rest)?;
        let (field_1, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
        Ok((Self { field_0, field_1 }, rest))
    }
}
