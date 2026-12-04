//! The decoded native payloads in this range of SCALE tags.

use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::substrate_fixed::fixed_u128::FixedU128;
use crate::registry::subtensor_runtime_common::currency::alpha_balance::AlphaBalance;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The fields of the upstream `TransactionFeePaidWithAlpha` variant.
#[derive(Debug, Clone, Copy)]
pub struct TransactionFeePaidWithAlpha {
    /// The `who` field of this event.
    pub who: AccountId32,
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `alpha_fee` field of this event.
    pub alpha_fee: AlphaBalance,
    /// The `tao_amount` field of this event.
    pub tao_amount: TaoBalance,
}

/// The fields of the upstream `BurnHalfLifeSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct BurnHalfLifeSet {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `burn_half_life` field of this event.
    pub burn_half_life: u16,
}

/// The fields of the upstream `BurnIncreaseMultSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct BurnIncreaseMultSet {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `burn_increase_mult` field of this event.
    pub burn_increase_mult: FixedU128,
}

/// The fields of the upstream `AutoParentDelegationEnabledSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct AutoParentDelegationEnabledSet {
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `enabled` field of this event.
    pub enabled: u8,
}

/// The fields of the upstream `StakeLocked` variant.
#[derive(Debug, Clone, Copy)]
pub struct StakeLocked {
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `amount` field of this event.
    pub amount: AlphaBalance,
}

/// The fields of the upstream `StakeUnlocked` variant.
#[derive(Debug, Clone, Copy)]
pub struct StakeUnlocked {
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `amount` field of this event.
    pub amount: AlphaBalance,
}

/// The fields of the upstream `LockMoved` variant.
#[derive(Debug, Clone, Copy)]
pub struct LockMoved {
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `origin_hotkey` field of this event.
    pub origin_hotkey: AccountId32,
    /// The `destination_hotkey` field of this event.
    pub destination_hotkey: AccountId32,
    /// The `netuid` field of this event.
    pub netuid: NetUid,
}

/// The fields of the upstream `ActivityCutoffFactorMilliSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct ActivityCutoffFactorMilliSet {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `factor_milli` field of this event.
    pub factor_milli: u32,
}
