//! The decoded native payloads in this range of SCALE tags.

use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::sp_runtime::dispatch_error::DispatchError;
use crate::registry::subtensor_runtime_common::currency::alpha_balance::AlphaBalance;
use crate::registry::subtensor_runtime_common::currency::gamma_balance::GammaBalance;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;
use crate::sequence::system_extrinsic_data::Cursor;

/// The fields of the upstream `GammaMinted` variant.
#[derive(Debug, Clone, Copy)]
pub struct GammaMinted {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `daily_spend_cap` field of this event.
    pub daily_spend_cap: Option<GammaBalance>,
    /// The `tao` field of this event.
    pub tao: TaoBalance,
    /// The `alpha` field of this event.
    pub alpha: AlphaBalance,
    /// The `value` field of this event.
    pub value: TaoBalance,
    /// The `gamma` field of this event.
    pub gamma: GammaBalance,
}

/// The fields of the upstream `GammaMoved` variant.
#[derive(Debug, Clone, Copy)]
pub struct GammaMoved {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `origin_hotkey` field of this event.
    pub origin_hotkey: AccountId32,
    /// The `destination_hotkey` field of this event.
    pub destination_hotkey: AccountId32,
    /// The `amount` field of this event.
    pub amount: GammaBalance,
}

/// The fields of the upstream `GammaDepositClosed` variant.
#[derive(Debug, Clone, Copy)]
pub struct GammaDepositClosed {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
}

/// The fields of the upstream `GammaDepositSpenderSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct GammaDepositSpenderSet {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `spender` field of this event.
    pub spender: AccountId32,
}

/// The fields of the upstream `GammaDepositDailySpendCapSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct GammaDepositDailySpendCapSet {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `daily_spend_cap` field of this event.
    pub daily_spend_cap: Option<GammaBalance>,
}

/// The fields of the upstream `GammaSpent` variant.
#[derive(Debug, Clone, Copy)]
pub struct GammaSpent {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `service` field of this event.
    pub service: AccountId32,
    /// The `amount` field of this event.
    pub amount: GammaBalance,
}

/// The fields of the upstream `GammaSpendSkipped` variant.
#[derive(Debug, Clone, Copy)]
pub struct GammaSpendSkipped {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `spender` field of this event.
    pub spender: AccountId32,
    /// The `amount` field of this event.
    pub amount: GammaBalance,
    /// The `reference` field of this event.
    pub reference: [u8; 32],
    /// The `reason` field of this event.
    pub reason: DispatchError,
}

/// The fields of the upstream `ServiceSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct ServiceSet<'input> {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `url` field of this event.
    pub url: Cursor<'input>,
}
