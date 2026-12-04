//! The decoded native payloads in this range of SCALE tags.

use crate::registry::sp_arithmetic::per_things::per_u16::PerU16;
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;
use crate::registry::variants::pallet_subtensor_pallet_event_view_sudid::ResultKind;

/// The fields of the upstream `MaxChildKeyTakeSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct MaxChildKeyTakeSet {
    /// The `value` field of this event.
    pub value: PerU16,
}

/// The fields of the upstream `ChildKeyTakeSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct ChildKeyTakeSet {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: PerU16,
}

/// The fields of the upstream `Sudid` variant.
#[derive(Debug, Clone, Copy)]
pub struct Sudid {
    /// The `value` field of this event.
    pub value: ResultKind,
}

/// The fields of the upstream `RegistrationAllowed` variant.
#[derive(Debug, Clone, Copy)]
pub struct RegistrationAllowed {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u8,
}

/// The fields of the upstream `PowRegistrationAllowed` variant.
#[derive(Debug, Clone, Copy)]
pub struct PowRegistrationAllowed {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u8,
}

/// The fields of the upstream `TempoSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct TempoSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u16,
}

/// The fields of the upstream `RAORecycledForRegistrationSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct RaoRecycledForRegistrationSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: TaoBalance,
}

/// The fields of the upstream `StakeThresholdSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct StakeThresholdSet {
    /// The `value` field of this event.
    pub value: u64,
}
