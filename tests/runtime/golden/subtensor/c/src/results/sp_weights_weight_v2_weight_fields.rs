//! The C layout `BittensorMetalNodeSubtensorSpWeightsWeightV2WeightFields`.

use runtime_interface::registry::sp_weights::weight_v2::weight;
use runtime_interface::sequence::compact::sp_weights_weight_v2_weight_ref_time::SpWeightsWeightV2WeightRefTime;

/// The frozen C carrier `BittensorMetalNodeSubtensorSpWeightsWeightV2WeightFields`.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Weight {
    /// The decoded `ref_time` compact.
    pub ref_time: SpWeightsWeightV2WeightRefTime,
    /// The decoded `proof_size` compact.
    pub proof_size: SpWeightsWeightV2WeightRefTime,
}

const _: () = assert!(
    size_of::<Weight>() == 2 * size_of::<u64>() && align_of::<Weight>() == align_of::<u64>(),
    "consecutive C compact values"
);

impl From<weight::Weight> for Weight {
    fn from(value: weight::Weight) -> Self {
        Self {
            ref_time: SpWeightsWeightV2WeightRefTime { value: value.ref_time },
            proof_size: SpWeightsWeightV2WeightRefTime { value: value.proof_size },
        }
    }
}
