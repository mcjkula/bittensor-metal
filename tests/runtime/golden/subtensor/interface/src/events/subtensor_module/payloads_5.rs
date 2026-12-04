//! The decoded native payloads in this range of SCALE tags.

use crate::registry::sp_arithmetic::per_things::per_u16::PerU16;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The fields of the upstream `MaxEpochsPerBlockSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct MaxEpochsPerBlockSet {
    /// The `value` field of this event.
    pub value: u8,
}

/// The fields of the upstream `TxRateLimitSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct TxRateLimitSet {
    /// The `value` field of this event.
    pub value: u64,
}

/// The fields of the upstream `TxDelegateTakeRateLimitSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct TxDelegateTakeRateLimitSet {
    /// The `value` field of this event.
    pub value: u64,
}

/// The fields of the upstream `TxChildKeyTakeRateLimitSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct TxChildKeyTakeRateLimitSet {
    /// The `value` field of this event.
    pub value: u64,
}

/// The fields of the upstream `AdminFreezeWindowSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct AdminFreezeWindowSet {
    /// The `value` field of this event.
    pub value: u16,
}

/// The fields of the upstream `OwnerHyperparamRateLimitSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct OwnerHyperparamRateLimitSet {
    /// The `value` field of this event.
    pub value: u16,
}

/// The fields of the upstream `MinChildKeyTakeSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct MinChildKeyTakeSet {
    /// The `value` field of this event.
    pub value: PerU16,
}

/// The fields of the upstream `MinChildKeyTakePerSubnetSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct MinChildKeyTakePerSubnetSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: PerU16,
}
