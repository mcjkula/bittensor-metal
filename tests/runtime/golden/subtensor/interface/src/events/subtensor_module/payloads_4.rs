//! The decoded native payloads in this range of SCALE tags.

use crate::registry::sp_arithmetic::per_things::per_u16::PerU16;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The fields of the upstream `DefaultTakeSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct DefaultTakeSet {
    /// The `value` field of this event.
    pub value: PerU16,
}

/// The fields of the upstream `WeightsVersionKeySet` variant.
#[derive(Debug, Clone, Copy)]
pub struct WeightsVersionKeySet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u64,
}

/// The fields of the upstream `MinDifficultySet` variant.
#[derive(Debug, Clone, Copy)]
pub struct MinDifficultySet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u64,
}

/// The fields of the upstream `MaxDifficultySet` variant.
#[derive(Debug, Clone, Copy)]
pub struct MaxDifficultySet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u64,
}

/// The fields of the upstream `ServingRateLimitSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct ServingRateLimitSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u64,
}

/// The fields of the upstream `BurnSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct BurnSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: TaoBalance,
}

/// The fields of the upstream `MaxBurnSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct MaxBurnSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: TaoBalance,
}

/// The fields of the upstream `MinBurnSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct MinBurnSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: TaoBalance,
}
