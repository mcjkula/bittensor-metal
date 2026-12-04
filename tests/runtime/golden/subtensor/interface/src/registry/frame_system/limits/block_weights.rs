//! The type `BlockWeights`.

use crate::registry::sp_weights::weight_v2::weight::Weight;
use crate::results::frame_system_limits_block_weights_per_class::FrameSystemLimitsBlockWeightsPerClass;

/// The fields of `BlockWeights`.
#[derive(Debug, Clone, Copy)]
pub struct BlockWeights {
    /// The `base_block` field.
    pub base_block: Weight,
    /// The `max_block` field.
    pub max_block: Weight,
    /// The `per_class` field.
    pub per_class: FrameSystemLimitsBlockWeightsPerClass,
}
