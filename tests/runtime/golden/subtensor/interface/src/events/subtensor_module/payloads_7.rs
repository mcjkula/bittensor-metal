//! The decoded native payloads in this range of SCALE tags.

use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The fields of the upstream `AdjustmentAlphaSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct AdjustmentAlphaSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u64,
}

/// The fields of the upstream `Faucet` variant.
#[derive(Debug, Clone, Copy)]
pub struct Faucet {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: u64,
}

/// The fields of the upstream `SubnetOwnerCutSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct SubnetOwnerCutSet {
    /// The `value` field of this event.
    pub value: u16,
}

/// The fields of the upstream `NetworkRateLimitSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct NetworkRateLimitSet {
    /// The `value` field of this event.
    pub value: u64,
}

/// The fields of the upstream `NetworkImmunityPeriodSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct NetworkImmunityPeriodSet {
    /// The `value` field of this event.
    pub value: u64,
}

/// The fields of the upstream `StartCallDelaySet` variant.
#[derive(Debug, Clone, Copy)]
pub struct StartCallDelaySet {
    /// The `value` field of this event.
    pub value: u64,
}

/// The fields of the upstream `NetworkMinLockCostSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct NetworkMinLockCostSet {
    /// The `value` field of this event.
    pub value: TaoBalance,
}

/// The fields of the upstream `SubnetLimitSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct SubnetLimitSet {
    /// The `value` field of this event.
    pub value: u16,
}
