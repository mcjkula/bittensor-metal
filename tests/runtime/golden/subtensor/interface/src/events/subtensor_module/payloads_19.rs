//! The decoded native payloads in this range of SCALE tags.

use crate::registry::pallet_subtensor::pallet::epoch_consensus::EpochConsensus;
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::sp_runtime::dispatch_error::DispatchError;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;
use crate::sequence::pallet_subtensor_pallet_event_view_subnet_emission_weights_set_weights::Cursor;

/// The fields of the upstream `BasketClaimDustSkipped` variant.
#[derive(Debug, Clone, Copy)]
pub struct BasketClaimDustSkipped {
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `rows` field of this event.
    pub rows: u32,
    /// The `forfeited_tao_est` field of this event.
    pub forfeited_tao_est: TaoBalance,
}

/// The fields of the upstream `NetworkRegistrationCancelled` variant.
#[derive(Debug, Clone, Copy)]
pub struct NetworkRegistrationCancelled {
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `lock_id` field of this event.
    pub lock_id: u32,
    /// The `error` field of this event.
    pub error: DispatchError,
}

/// The fields of the upstream `EpochConsensusSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct EpochConsensusSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: EpochConsensus,
}

/// The fields of the upstream `NullUidsPruningProgress` variant.
#[derive(Debug, Clone, Copy)]
pub struct NullUidsPruningProgress {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `target` field of this event.
    pub target: u16,
    /// The `remaining` field of this event.
    pub remaining: u16,
    /// The `removed` field of this event.
    pub removed: u16,
    /// The `cleared_commits` field of this event.
    pub cleared_commits: u32,
}

/// The fields of the upstream `RejectStakingHotkeyGrowthUpdated` variant.
#[derive(Debug, Clone, Copy)]
pub struct RejectStakingHotkeyGrowthUpdated {
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `enabled` field of this event.
    pub enabled: u8,
}

/// The fields of the upstream `HotkeySwapStakeRetained` variant.
#[derive(Debug, Clone, Copy)]
pub struct HotkeySwapStakeRetained {
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `old_hotkey` field of this event.
    pub old_hotkey: AccountId32,
    /// The `new_hotkey` field of this event.
    pub new_hotkey: AccountId32,
    /// The `netuid` field of this event.
    pub netuid: NetUid,
}

/// The fields of the upstream `SubnetEmissionWeightsSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct SubnetEmissionWeightsSet<'input> {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `weights` field of this event.
    pub weights: Cursor<'input>,
}

/// The fields of the upstream `TaoUsdPriceFed` variant.
#[derive(Debug, Clone, Copy)]
pub struct TaoUsdPriceFed {
    /// The `price` field of this event.
    pub price: u64,
}
