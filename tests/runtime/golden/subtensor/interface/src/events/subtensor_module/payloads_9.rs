//! The decoded native payloads in this range of SCALE tags.

use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;
use crate::sequence::pallet_subtensor_pallet_event_view_set_children_scheduled_field3::Cursor;

/// The fields of the upstream `ColdkeySwapped` variant.
#[derive(Debug, Clone, Copy)]
pub struct ColdkeySwapped {
    /// The `old_coldkey` field of this event.
    pub old_coldkey: AccountId32,
    /// The `new_coldkey` field of this event.
    pub new_coldkey: AccountId32,
}

/// The fields of the upstream `ColdkeySwapDisputed` variant.
#[derive(Debug, Clone, Copy)]
pub struct ColdkeySwapDisputed {
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
}

/// The fields of the upstream `AllBalanceUnstakedAndTransferredToNewColdkey` variant.
#[derive(Debug, Clone, Copy)]
pub struct AllBalanceUnstakedAndTransferredToNewColdkey {
    /// The `current_coldkey` field of this event.
    pub current_coldkey: AccountId32,
    /// The `new_coldkey` field of this event.
    pub new_coldkey: AccountId32,
    /// The `total_balance` field of this event.
    pub total_balance: TaoBalance,
}

/// The fields of the upstream `ArbitrationPeriodExtended` variant.
#[derive(Debug, Clone, Copy)]
pub struct ArbitrationPeriodExtended {
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
}

/// The fields of the upstream `SetChildrenScheduled` variant.
#[derive(Debug, Clone, Copy)]
pub struct SetChildrenScheduled<'input> {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: NetUid,
    /// The `field_2` field of this event.
    pub field_2: u64,
    /// The `field_3` field of this event.
    pub field_3: Cursor<'input>,
}

/// The fields of the upstream `SetChildren` variant.
#[derive(Debug, Clone, Copy)]
pub struct SetChildren<'input> {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: NetUid,
    /// The `field_2` field of this event.
    pub field_2: Cursor<'input>,
}

/// The fields of the upstream `ChainIdentitySet` variant.
#[derive(Debug, Clone, Copy)]
pub struct ChainIdentitySet {
    /// The `value` field of this event.
    pub value: AccountId32,
}

/// The fields of the upstream `SubnetIdentitySet` variant.
#[derive(Debug, Clone, Copy)]
pub struct SubnetIdentitySet {
    /// The `value` field of this event.
    pub value: NetUid,
}
