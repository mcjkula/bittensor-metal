//! The admitted record layout of `FrameSystemLimitsBlockWeights`.

use runtime_interface::registry::frame_system::limits::block_weights::BlockWeights;

use crate::results::frame_system_limits_block_weights_per_class::FrameSystemLimitsBlockWeightsPerClass;
use crate::results::sp_weights_weight_v2_weight_fields::Weight;

/// The fields of `FrameSystemLimitsBlockWeights`.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct FrameSystemLimitsBlockWeights {
    /// The `base_block` field.
    pub base_block: Weight,
    /// The `max_block` field.
    pub max_block: Weight,
    /// The `per_class` field.
    pub per_class: FrameSystemLimitsBlockWeightsPerClass,
}

const _: () = assert!(
    align_of::<FrameSystemLimitsBlockWeights>() == align_of::<u64>()
        && size_of::<FrameSystemLimitsBlockWeights>()
            == size_of::<Weight>()
                + size_of::<Weight>()
                + size_of::<FrameSystemLimitsBlockWeightsPerClass>(),
    "the frozen C product has consecutive aligned fields"
);

impl From<BlockWeights> for FrameSystemLimitsBlockWeights {
    fn from(value: BlockWeights) -> Self {
        Self {
            base_block: Weight::from(value.base_block),
            max_block: Weight::from(value.max_block),
            per_class: FrameSystemLimitsBlockWeightsPerClass::from(value.per_class),
        }
    }
}
