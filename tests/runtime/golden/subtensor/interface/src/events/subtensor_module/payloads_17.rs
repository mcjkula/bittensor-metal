//! The decoded native payloads in this range of SCALE tags.

use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::substrate_fixed::fixed_u128::FixedU128;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;
use crate::registry::variants::pallet_subtensor_pallet_event_view_network_registration_queued_identity::OptionKind;

/// The fields of the upstream `EpochTriggered` variant.
#[derive(Debug, Clone, Copy)]
pub struct EpochTriggered {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `by` field of this event.
    pub by: AccountId32,
    /// The `fires_at` field of this event.
    pub fires_at: u64,
}

/// The fields of the upstream `EpochDeferred` variant.
#[derive(Debug, Clone, Copy)]
pub struct EpochDeferred {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `from_block` field of this event.
    pub from_block: u64,
    /// The `to_block` field of this event.
    pub to_block: u64,
}

/// The fields of the upstream `EpochSkipped` variant.
#[derive(Debug, Clone, Copy)]
pub struct EpochSkipped {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `block` field of this event.
    pub block: u64,
}

/// The fields of the upstream `SubnetOwnerChanged` variant.
#[derive(Debug, Clone, Copy)]
pub struct SubnetOwnerChanged {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `old_coldkey` field of this event.
    pub old_coldkey: AccountId32,
    /// The `new_coldkey` field of this event.
    pub new_coldkey: AccountId32,
}

/// The fields of the upstream `PerpetualLockUpdated` variant.
#[derive(Debug, Clone, Copy)]
pub struct PerpetualLockUpdated {
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `enabled` field of this event.
    pub enabled: u8,
}

/// The fields of the upstream `NetworkRegistrationQueued` variant.
#[derive(Debug, Clone, Copy)]
pub struct NetworkRegistrationQueued<'input> {
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `mechid` field of this event.
    pub mechid: u16,
    /// The `identity` field of this event.
    pub identity: OptionKind<'input>,
    /// The `lock_amount` field of this event.
    pub lock_amount: TaoBalance,
    /// The `median_subnet_alpha_price` field of this event.
    pub median_subnet_alpha_price: FixedU128,
    /// The `registration_block` field of this event.
    pub registration_block: u64,
}

/// The fields of the upstream `RejectLockedAlphaUpdated` variant.
#[derive(Debug, Clone, Copy)]
pub struct RejectLockedAlphaUpdated {
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `enabled` field of this event.
    pub enabled: u8,
}

/// The fields of the upstream `StakeAndHotkeyTransferred` variant.
#[derive(Debug, Clone, Copy)]
pub struct StakeAndHotkeyTransferred {
    /// The `origin_coldkey` field of this event.
    pub origin_coldkey: AccountId32,
    /// The `destination_coldkey` field of this event.
    pub destination_coldkey: AccountId32,
    /// The `origin_hotkey` field of this event.
    pub origin_hotkey: AccountId32,
    /// The `destination_hotkey` field of this event.
    pub destination_hotkey: AccountId32,
    /// The `origin_netuid` field of this event.
    pub origin_netuid: NetUid,
    /// The `destination_netuid` field of this event.
    pub destination_netuid: NetUid,
    /// The `amount` field of this event.
    pub amount: TaoBalance,
}
