//! The decoded native payloads in this range of SCALE tags.

use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::currency::alpha_balance::AlphaBalance;
use crate::registry::subtensor_runtime_common::currency::gamma_balance::GammaBalance;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use crate::registry::subtensor_runtime_common::mech_id::MechId;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;
use crate::sequence::pallet_subtensor_pallet_event_view_subnet_gamma_emission_set_shares::Cursor;

/// The fields of the upstream `ServiceRemoved` variant.
#[derive(Debug, Clone, Copy)]
pub struct ServiceRemoved {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
}

/// The fields of the upstream `SubnetGammaEmissionSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct SubnetGammaEmissionSet<'input> {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `shares` field of this event.
    pub shares: Cursor<'input>,
}

/// The fields of the upstream `GammaEmissionMinted` variant.
#[derive(Debug, Clone, Copy)]
pub struct GammaEmissionMinted {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `target` field of this event.
    pub target: NetUid,
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `alpha_sold` field of this event.
    pub alpha_sold: AlphaBalance,
    /// The `tao` field of this event.
    pub tao: TaoBalance,
    /// The `alpha` field of this event.
    pub alpha: AlphaBalance,
    /// The `value` field of this event.
    pub value: TaoBalance,
    /// The `gamma` field of this event.
    pub gamma: GammaBalance,
}

/// The fields of the upstream `MaxTimelockedCommitsPerHotkeySet` variant.
#[derive(Debug, Clone, Copy)]
pub struct MaxTimelockedCommitsPerHotkeySet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u8,
}

/// The fields of the upstream `MechWeightDelegateSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct MechWeightDelegateSet {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `mecid` field of this event.
    pub mecid: MechId,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `delegate` field of this event.
    pub delegate: Option<AccountId32>,
}

/// The fields of the upstream `GammaDeposited` variant.
#[derive(Debug, Clone, Copy)]
pub struct GammaDeposited {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `daily_spend_cap` field of this event.
    pub daily_spend_cap: Option<GammaBalance>,
    /// The `amount` field of this event.
    pub amount: GammaBalance,
}

/// The fields of the upstream `GammaWithdrawn` variant.
#[derive(Debug, Clone, Copy)]
pub struct GammaWithdrawn {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `amount` field of this event.
    pub amount: GammaBalance,
}

/// The fields of the upstream `GammaTransferred` variant.
#[derive(Debug, Clone, Copy)]
pub struct GammaTransferred {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `origin_coldkey` field of this event.
    pub origin_coldkey: AccountId32,
    /// The `destination_coldkey` field of this event.
    pub destination_coldkey: AccountId32,
    /// The `origin_hotkey` field of this event.
    pub origin_hotkey: Option<AccountId32>,
    /// The `destination_hotkey` field of this event.
    pub destination_hotkey: Option<AccountId32>,
    /// The `amount` field of this event.
    pub amount: GammaBalance,
}
