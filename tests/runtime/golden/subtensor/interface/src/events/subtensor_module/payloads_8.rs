//! The decoded native payloads in this range of SCALE tags.

use crate::registry::primitive_types::h256;
use crate::registry::sp_arithmetic::per_things::per_u16::PerU16;
use crate::registry::sp_core::crypto::account_id32::AccountId32;

/// The fields of the upstream `NetworkLockCostReductionIntervalSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct NetworkLockCostReductionIntervalSet {
    /// The `value` field of this event.
    pub value: u64,
}

/// The fields of the upstream `TakeDecreased` variant.
#[derive(Debug, Clone, Copy)]
pub struct TakeDecreased {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: AccountId32,
    /// The `field_2` field of this event.
    pub field_2: PerU16,
}

/// The fields of the upstream `TakeIncreased` variant.
#[derive(Debug, Clone, Copy)]
pub struct TakeIncreased {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: AccountId32,
    /// The `field_2` field of this event.
    pub field_2: PerU16,
}

/// The fields of the upstream `HotkeySwapped` variant.
#[derive(Debug, Clone, Copy)]
pub struct HotkeySwapped {
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `old_hotkey` field of this event.
    pub old_hotkey: AccountId32,
    /// The `new_hotkey` field of this event.
    pub new_hotkey: AccountId32,
}

/// The fields of the upstream `MaxDelegateTakeSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct MaxDelegateTakeSet {
    /// The `value` field of this event.
    pub value: PerU16,
}

/// The fields of the upstream `MinDelegateTakeSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct MinDelegateTakeSet {
    /// The `value` field of this event.
    pub value: PerU16,
}

/// The fields of the upstream `ColdkeySwapAnnounced` variant.
#[derive(Debug, Clone, Copy)]
pub struct ColdkeySwapAnnounced {
    /// The `who` field of this event.
    pub who: AccountId32,
    /// The `new_coldkey_hash` field of this event.
    pub new_coldkey_hash: h256::H256,
}

/// The fields of the upstream `ColdkeySwapReset` variant.
#[derive(Debug, Clone, Copy)]
pub struct ColdkeySwapReset {
    /// The `who` field of this event.
    pub who: AccountId32,
}
