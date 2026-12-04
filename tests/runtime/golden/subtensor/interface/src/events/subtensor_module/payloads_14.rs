//! The decoded native payloads in this range of SCALE tags.

use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The fields of the upstream `MinAllowedUidsSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct MinAllowedUidsSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u16,
}

/// The fields of the upstream `AutoStakeDestinationSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct AutoStakeDestinationSet {
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
}

/// The fields of the upstream `MinNonImmuneUidsSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct MinNonImmuneUidsSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u16,
}

/// The fields of the upstream `RootClaimed` variant.
#[derive(Debug, Clone, Copy)]
pub struct RootClaimed {
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `tao` field of this event.
    pub tao: TaoBalance,
}

/// The fields of the upstream `BasketDeposited` variant.
#[derive(Debug, Clone, Copy)]
pub struct BasketDeposited {
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `tao` field of this event.
    pub tao: TaoBalance,
    /// The `shares` field of this event.
    pub shares: u64,
}

/// The fields of the upstream `BasketStakedIn` variant.
#[derive(Debug, Clone, Copy)]
pub struct BasketStakedIn {
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `tao` field of this event.
    pub tao: TaoBalance,
    /// The `value` field of this event.
    pub value: TaoBalance,
    /// The `shares` field of this event.
    pub shares: u64,
}

/// The fields of the upstream `BasketClaimed` variant.
#[derive(Debug, Clone, Copy)]
pub struct BasketClaimed {
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `tao` field of this event.
    pub tao: TaoBalance,
}

/// The fields of the upstream `BasketHoldingConverted` variant.
#[derive(Debug, Clone, Copy)]
pub struct BasketHoldingConverted {
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `tao` field of this event.
    pub tao: TaoBalance,
}
