//! The admitted record layout of `FrameSystemLimitsBlockWeightsPerClass`.

use crate::registry::frame_system::limits::weights_per_class::WeightsPerClass;

/// The fields of `FrameSystemLimitsBlockWeightsPerClass`.
#[derive(Debug, Clone, Copy)]
pub struct FrameSystemLimitsBlockWeightsPerClass {
    /// The `normal` field.
    pub normal: WeightsPerClass,
    /// The `operational` field.
    pub operational: WeightsPerClass,
    /// The `mandatory` field.
    pub mandatory: WeightsPerClass,
}
