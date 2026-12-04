//! The admitted record layout of `FrameSystemLimitsBlockWeightsPerClass`.

use runtime_interface::results::frame_system_limits_block_weights_per_class;

use crate::results::frame_system_limits_weights_per_class::FrameSystemLimitsWeightsPerClass;

/// The fields of `FrameSystemLimitsBlockWeightsPerClass`.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct FrameSystemLimitsBlockWeightsPerClass {
    /// The `normal` field.
    pub normal: FrameSystemLimitsWeightsPerClass,
    /// The `operational` field.
    pub operational: FrameSystemLimitsWeightsPerClass,
    /// The `mandatory` field.
    pub mandatory: FrameSystemLimitsWeightsPerClass,
}

const _: () = assert!(
    align_of::<FrameSystemLimitsBlockWeightsPerClass>() == align_of::<u64>()
        && size_of::<FrameSystemLimitsBlockWeightsPerClass>()
            == size_of::<FrameSystemLimitsWeightsPerClass>()
                + size_of::<FrameSystemLimitsWeightsPerClass>()
                + size_of::<FrameSystemLimitsWeightsPerClass>(),
    "the frozen C product has consecutive aligned fields"
);

impl From<frame_system_limits_block_weights_per_class::FrameSystemLimitsBlockWeightsPerClass>
    for FrameSystemLimitsBlockWeightsPerClass
{
    fn from(
        value: frame_system_limits_block_weights_per_class::FrameSystemLimitsBlockWeightsPerClass,
    ) -> Self {
        Self {
            normal: FrameSystemLimitsWeightsPerClass::from(value.normal),
            operational: FrameSystemLimitsWeightsPerClass::from(value.operational),
            mandatory: FrameSystemLimitsWeightsPerClass::from(value.mandatory),
        }
    }
}
