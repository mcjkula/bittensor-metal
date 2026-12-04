//! The decoded native payloads in this range of SCALE tags.

use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The fields of the upstream `ActivityCutoffSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct ActivityCutoffSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u16,
}

/// The fields of the upstream `RhoSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct RhoSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u16,
}

/// The fields of the upstream `AlphaSigmoidSteepnessSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct AlphaSigmoidSteepnessSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: i16,
}

/// The fields of the upstream `KappaSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct KappaSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u16,
}

/// The fields of the upstream `MinAllowedWeightSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct MinAllowedWeightSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u16,
}

/// The fields of the upstream `ValidatorPruneLenSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct ValidatorPruneLenSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u64,
}

/// The fields of the upstream `ScalingLawPowerSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct ScalingLawPowerSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u16,
}

/// The fields of the upstream `WeightsSetRateLimitSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct WeightsSetRateLimitSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u64,
}
