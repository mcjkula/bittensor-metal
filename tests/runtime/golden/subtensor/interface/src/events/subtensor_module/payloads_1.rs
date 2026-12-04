//! The decoded native payloads in this range of SCALE tags.

use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The fields of the upstream `BulkNeuronsRegistered` variant.
#[derive(Debug, Clone, Copy)]
pub struct BulkNeuronsRegistered {
    /// The `field_0` field of this event.
    pub field_0: u16,
    /// The `field_1` field of this event.
    pub field_1: u16,
}

/// The fields of the upstream `BulkBalancesSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct BulkBalancesSet {
    /// The `field_0` field of this event.
    pub field_0: u16,
    /// The `field_1` field of this event.
    pub field_1: u16,
}

/// The fields of the upstream `MaxAllowedUidsSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct MaxAllowedUidsSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u16,
}

/// The fields of the upstream `MaxWeightLimitSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct MaxWeightLimitSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u16,
}

/// The fields of the upstream `DifficultySet` variant.
#[derive(Debug, Clone, Copy)]
pub struct DifficultySet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u64,
}

/// The fields of the upstream `AdjustmentIntervalSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct AdjustmentIntervalSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u16,
}

/// The fields of the upstream `RegistrationPerIntervalSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct RegistrationPerIntervalSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u16,
}

/// The fields of the upstream `MaxRegistrationsPerBlockSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct MaxRegistrationsPerBlockSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u16,
}
