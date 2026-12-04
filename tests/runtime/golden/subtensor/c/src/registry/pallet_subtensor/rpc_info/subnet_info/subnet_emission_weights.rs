//! The type `pallet_subtensor.rpc_info.subnet_info.SubnetEmissionWeightsInfo`.

use runtime_interface::registry::pallet_subtensor::rpc_info::subnet_info::subnet_emission_weights::SubnetEmissionWeights;
use runtime_interface::sequence::compact::pallet_subtensor_pallet_event_view_batch_weights_completed_field0_item::PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item;
use runtime_interface::sequence::compact::sp_weights_weight_v2_weight_ref_time::SpWeightsWeightV2WeightRefTime;

use crate::sequence::Cursor;

/// The fixed C fields of the `SubnetEmissionWeightsRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct SubnetEmissionWeightsRecord {
    /// The `netuid` field of this event.
    pub netuid: PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item,
    /// The initialized bytes before `weights`.
    pub padding_weights: [u8; if size_of::<usize>() == 4 { 2 } else { 6 }],
    /// The `weights` field of this event.
    pub weights: Cursor<165>,
    /// The `burn` field of this event.
    pub burn: SpWeightsWeightV2WeightRefTime,
    /// The `recycle` field of this event.
    pub recycle: SpWeightsWeightV2WeightRefTime,
    /// The `owner` field of this event.
    pub owner: SpWeightsWeightV2WeightRefTime,
    /// The `validator` field of this event.
    pub validator: SpWeightsWeightV2WeightRefTime,
    /// The `miner` field of this event.
    pub miner: SpWeightsWeightV2WeightRefTime,
    /// The `root_baseline_share` field of this event.
    pub root_baseline_share: SpWeightsWeightV2WeightRefTime,
    /// The `root_share` field of this event.
    pub root_share: SpWeightsWeightV2WeightRefTime,
    /// The `created_via_lease` field of this event.
    pub created_via_lease: u8,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 7],
}

const _: () = assert!(
    size_of::<SubnetEmissionWeightsRecord>() == if size_of::<usize>() == 4 { 88 } else { 112 }
        && align_of::<SubnetEmissionWeightsRecord>() == 8,
    "the initialized payload"
);

impl From<SubnetEmissionWeights<'_>> for SubnetEmissionWeightsRecord {
    fn from(decoded: SubnetEmissionWeights<'_>) -> Self {
        let SubnetEmissionWeights {
            netuid,
            weights,
            burn,
            recycle,
            owner,
            validator,
            miner,
            root_baseline_share,
            root_share,
            created_via_lease,
        } = decoded;
        Self {
            netuid,
            padding_weights: [0; if size_of::<usize>() == 4 { 2 } else { 6 }],
            weights: Cursor::<165>::start_counted(&weights.remaining()),
            burn,
            recycle,
            owner,
            validator,
            miner,
            root_baseline_share,
            root_share,
            created_via_lease,
            padding: [0; 7],
        }
    }
}
