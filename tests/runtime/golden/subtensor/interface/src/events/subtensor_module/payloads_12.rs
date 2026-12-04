//! The decoded native payloads in this range of SCALE tags.

use crate::registry::primitive_types::h160;
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::currency::alpha_balance::AlphaBalance;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The fields of the upstream `FirstEmissionBlockNumberSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct FirstEmissionBlockNumberSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u64,
}

/// The fields of the upstream `AlphaRecycled` variant.
#[derive(Debug, Clone, Copy)]
pub struct AlphaRecycled {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: AccountId32,
    /// The `field_2` field of this event.
    pub field_2: AlphaBalance,
    /// The `field_3` field of this event.
    pub field_3: NetUid,
}

/// The fields of the upstream `AlphaBurned` variant.
#[derive(Debug, Clone, Copy)]
pub struct AlphaBurned {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: AccountId32,
    /// The `field_2` field of this event.
    pub field_2: AlphaBalance,
    /// The `field_3` field of this event.
    pub field_3: NetUid,
}

/// The fields of the upstream `EvmKeyAssociated` variant.
#[derive(Debug, Clone, Copy)]
pub struct EvmKeyAssociated {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `evm_key` field of this event.
    pub evm_key: h160::H160,
    /// The `block_associated` field of this event.
    pub block_associated: u64,
}

/// The fields of the upstream `CRV3WeightsRevealed` variant.
#[derive(Debug, Clone, Copy)]
pub struct Crv3WeightsRevealed {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: AccountId32,
}

/// The fields of the upstream `CommitRevealPeriodsSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct CommitRevealPeriodsSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u64,
}

/// The fields of the upstream `CommitRevealEnabled` variant.
#[derive(Debug, Clone, Copy)]
pub struct CommitRevealEnabled {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u8,
}

/// The fields of the upstream `HotkeySwappedOnSubnet` variant.
#[derive(Debug, Clone, Copy)]
pub struct HotkeySwappedOnSubnet {
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `old_hotkey` field of this event.
    pub old_hotkey: AccountId32,
    /// The `new_hotkey` field of this event.
    pub new_hotkey: AccountId32,
    /// The `netuid` field of this event.
    pub netuid: NetUid,
}
