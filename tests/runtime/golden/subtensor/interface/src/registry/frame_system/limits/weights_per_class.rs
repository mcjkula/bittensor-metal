//! The type `WeightsPerClass`.

use crate::registry::sp_weights::weight_v2::weight::Weight;

/// The fields of `WeightsPerClass`.
#[derive(Debug, Clone, Copy)]
pub struct WeightsPerClass {
    /// The `base_extrinsic` field.
    pub base_extrinsic: Weight,
    /// The `max_extrinsic` field.
    pub max_extrinsic: Option<Weight>,
    /// The `max_total` field.
    pub max_total: Option<Weight>,
    /// The `reserved` field.
    pub reserved: Option<Weight>,
}
