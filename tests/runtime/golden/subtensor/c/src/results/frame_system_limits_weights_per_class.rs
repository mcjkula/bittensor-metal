//! The admitted record layout of `FrameSystemLimitsWeightsPerClass`.

use runtime_interface::registry::frame_system::limits::weights_per_class::WeightsPerClass;

use crate::results::frame_system_limits_weights_per_class_max_extrinsic::FrameSystemLimitsWeightsPerClassMaxExtrinsic;
use crate::results::sp_weights_weight_v2_weight_fields::Weight;

/// The fields of `FrameSystemLimitsWeightsPerClass`.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct FrameSystemLimitsWeightsPerClass {
    /// The `base_extrinsic` field.
    pub base_extrinsic: Weight,
    /// The `max_extrinsic` field.
    pub max_extrinsic: FrameSystemLimitsWeightsPerClassMaxExtrinsic,
    /// The `max_total` field.
    pub max_total: FrameSystemLimitsWeightsPerClassMaxExtrinsic,
    /// The `reserved` field.
    pub reserved: FrameSystemLimitsWeightsPerClassMaxExtrinsic,
}

const _: () = assert!(
    align_of::<FrameSystemLimitsWeightsPerClass>() == align_of::<u64>()
        && size_of::<FrameSystemLimitsWeightsPerClass>()
            == size_of::<Weight>()
                + size_of::<FrameSystemLimitsWeightsPerClassMaxExtrinsic>()
                + size_of::<FrameSystemLimitsWeightsPerClassMaxExtrinsic>()
                + size_of::<FrameSystemLimitsWeightsPerClassMaxExtrinsic>(),
    "the frozen C product has consecutive aligned fields"
);

impl From<WeightsPerClass> for FrameSystemLimitsWeightsPerClass {
    fn from(value: WeightsPerClass) -> Self {
        Self {
            base_extrinsic: Weight::from(value.base_extrinsic),
            max_extrinsic: FrameSystemLimitsWeightsPerClassMaxExtrinsic::from(value.max_extrinsic),
            max_total: FrameSystemLimitsWeightsPerClassMaxExtrinsic::from(value.max_total),
            reserved: FrameSystemLimitsWeightsPerClassMaxExtrinsic::from(value.reserved),
        }
    }
}
