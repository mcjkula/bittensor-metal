//! The decoded native payloads in this range of SCALE tags.

use crate::registry::pallet_subtensor::pallet::consensus_mode::ConsensusMode;
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::currency::alpha_balance::AlphaBalance;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The fields of the upstream `CollateralLocked` variant.
#[derive(Debug, Clone, Copy)]
pub struct CollateralLocked {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `locked` field of this event.
    pub locked: AlphaBalance,
    /// The `total_locked` field of this event.
    pub total_locked: AlphaBalance,
}

/// The fields of the upstream `MinCollateralSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct MinCollateralSet {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `min_locked` field of this event.
    pub min_locked: AlphaBalance,
}

/// The fields of the upstream `LiquidAlphaConsensusModeSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct LiquidAlphaConsensusModeSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: ConsensusMode,
}

/// The fields of the upstream `BetaBaselineStamped` variant.
#[derive(Debug, Clone, Copy)]
pub struct BetaBaselineStamped {
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
}

/// The fields of the upstream `BasketAlphaWrittenOff` variant.
#[derive(Debug, Clone, Copy)]
pub struct BasketAlphaWrittenOff {
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `alpha` field of this event.
    pub alpha: AlphaBalance,
}

/// The fields of the upstream `SubnetLeaseDividendSkipped` variant.
#[derive(Debug, Clone, Copy)]
pub struct SubnetLeaseDividendSkipped {
    /// The `lease_id` field of this event.
    pub lease_id: u32,
    /// The `contributor` field of this event.
    pub contributor: AccountId32,
    /// The `alpha` field of this event.
    pub alpha: AlphaBalance,
}

/// The fields of the upstream `SharePoolDenominatorReconciled` variant.
#[derive(Debug, Clone, Copy)]
pub struct SharePoolDenominatorReconciled {
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `netuid` field of this event.
    pub netuid: NetUid,
}

/// The fields of the upstream `BasketSwapped` variant.
#[derive(Debug, Clone, Copy)]
pub struct BasketSwapped {
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `origin_netuid` field of this event.
    pub origin_netuid: NetUid,
    /// The `destination_netuid` field of this event.
    pub destination_netuid: NetUid,
    /// The `alpha_sold` field of this event.
    pub alpha_sold: AlphaBalance,
    /// The `tao_mid` field of this event.
    pub tao_mid: TaoBalance,
    /// The `alpha_bought` field of this event.
    pub alpha_bought: AlphaBalance,
}
