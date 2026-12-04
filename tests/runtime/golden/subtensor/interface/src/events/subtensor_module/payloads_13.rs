//! The decoded native payloads in this range of SCALE tags.

use crate::registry::primitive_types::h256;
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::currency::alpha_balance::AlphaBalance;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;
use crate::registry::subtensor_runtime_common::net_uid_storage_index::NetUidStorageIndex;
use crate::registry::variants::pallet_subtensor_pallet_event_view_subnet_lease_created_end_block::OptionKind;
use crate::sequence::{
    pallet_subtensor_pallet_event_view_incentive_alpha_emitted_to_miners_emissions,
    system_extrinsic_data,
};

/// The fields of the upstream `SubnetLeaseCreated` variant.
#[derive(Debug, Clone, Copy)]
pub struct SubnetLeaseCreated {
    /// The `beneficiary` field of this event.
    pub beneficiary: AccountId32,
    /// The `lease_id` field of this event.
    pub lease_id: u32,
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `end_block` field of this event.
    pub end_block: OptionKind,
}

/// The fields of the upstream `SubnetLeaseTerminated` variant.
#[derive(Debug, Clone, Copy)]
pub struct SubnetLeaseTerminated {
    /// The `beneficiary` field of this event.
    pub beneficiary: AccountId32,
    /// The `netuid` field of this event.
    pub netuid: NetUid,
}

/// The fields of the upstream `SymbolUpdated` variant.
#[derive(Debug, Clone, Copy)]
pub struct SymbolUpdated<'input> {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `symbol` field of this event.
    pub symbol: system_extrinsic_data::Cursor<'input>,
}

/// The fields of the upstream `CommitRevealVersionSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct CommitRevealVersionSet {
    /// The `value` field of this event.
    pub value: u16,
}

/// The fields of the upstream `TimelockedWeightsCommitted` variant.
#[derive(Debug, Clone, Copy)]
pub struct TimelockedWeightsCommitted {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: NetUidStorageIndex,
    /// The `field_2` field of this event.
    pub field_2: h256::H256,
    /// The `field_3` field of this event.
    pub field_3: u64,
}

/// The fields of the upstream `TimelockedWeightsRevealed` variant.
#[derive(Debug, Clone, Copy)]
pub struct TimelockedWeightsRevealed {
    /// The `field_0` field of this event.
    pub field_0: NetUidStorageIndex,
    /// The `field_1` field of this event.
    pub field_1: AccountId32,
}

/// The fields of the upstream `AutoStakeAdded` variant.
#[derive(Debug, Clone, Copy)]
pub struct AutoStakeAdded {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `destination` field of this event.
    pub destination: AccountId32,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `owner` field of this event.
    pub owner: AccountId32,
    /// The `incentive` field of this event.
    pub incentive: AlphaBalance,
}

/// The fields of the upstream `IncentiveAlphaEmittedToMiners` variant.
#[derive(Debug, Clone, Copy)]
pub struct IncentiveAlphaEmittedToMiners<'input> {
    /// The `netuid` field of this event.
    pub netuid: NetUidStorageIndex,
    /// The `emissions` field of this event.
    pub emissions:
        pallet_subtensor_pallet_event_view_incentive_alpha_emitted_to_miners_emissions::Cursor<
            'input,
        >,
}
