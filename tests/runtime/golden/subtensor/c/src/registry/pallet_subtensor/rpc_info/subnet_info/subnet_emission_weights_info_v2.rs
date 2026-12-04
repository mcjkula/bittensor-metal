//! The type `pallet_subtensor.rpc_info.subnet_info.SubnetEmissionWeightsInfoV2`.

use runtime_interface::registry::pallet_subtensor::rpc_info::subnet_info::subnet_emission_weights_info_v2::SubnetEmissionWeightsInfoV2;
use runtime_interface::sequence::compact::pallet_subtensor_pallet_event_view_batch_weights_completed_field0_item::PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item;
use runtime_interface::sequence::compact::sp_weights_weight_v2_weight_ref_time::SpWeightsWeightV2WeightRefTime;

use crate::sequence::Cursor;

/// The fixed C fields of the `SubnetEmissionWeightsInfoV2Record` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct SubnetEmissionWeightsInfoV2Record {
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
    /// The initialized bytes before `gamma_shares`.
    pub padding_gamma_shares: [u8; if size_of::<usize>() == 4 { 3 } else { 7 }],
    /// The `gamma_shares` field of this event.
    pub gamma_shares: Cursor<696>,
}

const _: () = assert!(
    size_of::<SubnetEmissionWeightsInfoV2Record>()
        == if size_of::<usize>() == 4 { 104 } else { 152 }
        && align_of::<SubnetEmissionWeightsInfoV2Record>() == 8,
    "the initialized payload"
);

impl From<SubnetEmissionWeightsInfoV2<'_>> for SubnetEmissionWeightsInfoV2Record {
    fn from(decoded: SubnetEmissionWeightsInfoV2<'_>) -> Self {
        let SubnetEmissionWeightsInfoV2 {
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
            gamma_shares,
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
            padding_gamma_shares: [0; if size_of::<usize>() == 4 { 3 } else { 7 }],
            gamma_shares: Cursor::<696>::start_counted(&gamma_shares.remaining()),
        }
    }
}
