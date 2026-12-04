//! The decoded native payloads in this range of SCALE tags.

use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::currency::alpha_balance::AlphaBalance;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The fields of the upstream `VotingPowerTrackingEnabled` variant.
#[derive(Debug, Clone, Copy)]
pub struct VotingPowerTrackingEnabled {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
}

/// The fields of the upstream `VotingPowerTrackingDisableScheduled` variant.
#[derive(Debug, Clone, Copy)]
pub struct VotingPowerTrackingDisableScheduled {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `disable_at_block` field of this event.
    pub disable_at_block: u64,
}

/// The fields of the upstream `VotingPowerTrackingDisabled` variant.
#[derive(Debug, Clone, Copy)]
pub struct VotingPowerTrackingDisabled {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
}

/// The fields of the upstream `VotingPowerEmaAlphaSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct VotingPowerEmaAlphaSet {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `alpha` field of this event.
    pub alpha: u64,
}

/// The fields of the upstream `SubnetLeaseDividendsDistributed` variant.
#[derive(Debug, Clone, Copy)]
pub struct SubnetLeaseDividendsDistributed {
    /// The `lease_id` field of this event.
    pub lease_id: u32,
    /// The `contributor` field of this event.
    pub contributor: AccountId32,
    /// The `alpha` field of this event.
    pub alpha: AlphaBalance,
}

/// The fields of the upstream `AddStakeBurn` variant.
#[derive(Debug, Clone, Copy)]
pub struct AddStakeBurn {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `amount` field of this event.
    pub amount: TaoBalance,
    /// The `alpha` field of this event.
    pub alpha: AlphaBalance,
}

/// The fields of the upstream `NetworkDissolveCleanupCompleted` variant.
#[derive(Debug, Clone, Copy)]
pub struct NetworkDissolveCleanupCompleted {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
}

/// The fields of the upstream `ColdkeySwapCleared` variant.
#[derive(Debug, Clone, Copy)]
pub struct ColdkeySwapCleared {
    /// The `who` field of this event.
    pub who: AccountId32,
}
