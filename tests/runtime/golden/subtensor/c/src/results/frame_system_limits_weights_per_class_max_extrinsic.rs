//! The admitted record layout of `FrameSystemLimitsWeightsPerClassMaxExtrinsic`.

use runtime_interface::registry::sp_weights::weight_v2::weight;

use crate::results::sp_weights_weight_v2_weight_fields;

/// An optional compact record in the frozen C carrier.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct FrameSystemLimitsWeightsPerClassMaxExtrinsic {
    /// The SCALE option tag.
    kind: u8,
    /// Initialized alignment bytes before the C union.
    padding: [u8; align_of::<sp_weights_weight_v2_weight_fields::Weight>() - 1],
    /// The union's sole payload, zero when absent.
    value: sp_weights_weight_v2_weight_fields::Weight,
}

const _: () = assert!(
    core::mem::offset_of!(FrameSystemLimitsWeightsPerClassMaxExtrinsic, value)
        == align_of::<sp_weights_weight_v2_weight_fields::Weight>()
        && size_of::<FrameSystemLimitsWeightsPerClassMaxExtrinsic>()
            == align_of::<sp_weights_weight_v2_weight_fields::Weight>()
                + size_of::<sp_weights_weight_v2_weight_fields::Weight>(),
    "the C union occupies its full aligned payload"
);

impl From<Option<weight::Weight>> for FrameSystemLimitsWeightsPerClassMaxExtrinsic {
    fn from(value: Option<weight::Weight>) -> Self {
        let (kind, payload) = match value {
            Some(payload) => (1, payload),
            None => (0, weight::Weight { ref_time: 0, proof_size: 0 }),
        };
        Self {
            kind,
            padding: [0; align_of::<sp_weights_weight_v2_weight_fields::Weight>() - 1],
            value: sp_weights_weight_v2_weight_fields::Weight::from(payload),
        }
    }
}
