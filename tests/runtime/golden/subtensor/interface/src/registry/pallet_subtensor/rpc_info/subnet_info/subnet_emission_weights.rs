//! The type `pallet_subtensor.rpc_info.subnet_info.SubnetEmissionWeightsInfo`.

use crate::fixed::{self, DecodeError};
use crate::sequence::compact::pallet_subtensor_pallet_event_view_batch_weights_completed_field0_item::PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item;
use crate::sequence::compact::sp_weights_weight_v2_weight_ref_time::SpWeightsWeightV2WeightRefTime;
use crate::sequence::pallet_subtensor_rpc_info_metagraph_metagraph_last_update::Cursor;

/// The decoded fields of `pallet_subtensor.rpc_info.subnet_info.SubnetEmissionWeightsInfo`.
#[derive(Debug, Clone, Copy)]
pub struct SubnetEmissionWeights<'input> {
    /// The `netuid` field of this event.
    pub netuid: PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item,
    /// The `weights` field of this event.
    pub weights: Cursor<'input>,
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
}

impl<'input> SubnetEmissionWeights<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (netuid, rest) =
            PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item::decode(rest)?;
        let (weights, rest) = Cursor::read_event(rest)?;
        let (burn, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
        let (recycle, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
        let (owner, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
        let (validator, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
        let (miner, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
        let (root_baseline_share, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
        let (root_share, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
        let (created_via_lease, rest) = fixed::boolean(rest)?;
        Ok((
            Self {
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
            },
            rest,
        ))
    }
}
