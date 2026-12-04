//! The decoded native payloads in this range of SCALE tags.

use crate::registry::sp_arithmetic::per_things::per_u16::PerU16;
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The fields of the upstream `ImmunityPeriodSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct ImmunityPeriodSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u16,
}

/// The fields of the upstream `BondsMovingAverageSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct BondsMovingAverageSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u64,
}

/// The fields of the upstream `BondsPenaltySet` variant.
#[derive(Debug, Clone, Copy)]
pub struct BondsPenaltySet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u16,
}

/// The fields of the upstream `BondsResetOnSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct BondsResetOnSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u8,
}

/// The fields of the upstream `MaxAllowedValidatorsSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct MaxAllowedValidatorsSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u16,
}

/// The fields of the upstream `AxonServed` variant.
#[derive(Debug, Clone, Copy)]
pub struct AxonServed {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: AccountId32,
}

/// The fields of the upstream `PrometheusServed` variant.
#[derive(Debug, Clone, Copy)]
pub struct PrometheusServed {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: AccountId32,
}

/// The fields of the upstream `DelegateAdded` variant.
#[derive(Debug, Clone, Copy)]
pub struct DelegateAdded {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: AccountId32,
    /// The `field_2` field of this event.
    pub field_2: PerU16,
}
