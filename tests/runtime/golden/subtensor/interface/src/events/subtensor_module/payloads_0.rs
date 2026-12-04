//! The decoded native payloads in this range of SCALE tags.

use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::currency::alpha_balance::AlphaBalance;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;
use crate::registry::subtensor_runtime_common::net_uid_storage_index::NetUidStorageIndex;

/// The fields of the upstream `NetworkAdded` variant.
#[derive(Debug, Clone, Copy)]
pub struct NetworkAdded {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u16,
}

/// The fields of the upstream `NetworkRemoved` variant.
#[derive(Debug, Clone, Copy)]
pub struct NetworkRemoved {
    /// The `value` field of this event.
    pub value: NetUid,
}

/// The fields of the upstream `StakeAdded` variant.
#[derive(Debug, Clone, Copy)]
pub struct StakeAdded {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: AccountId32,
    /// The `field_2` field of this event.
    pub field_2: TaoBalance,
    /// The `field_3` field of this event.
    pub field_3: AlphaBalance,
    /// The `field_4` field of this event.
    pub field_4: NetUid,
    /// The `field_5` field of this event.
    pub field_5: u64,
}

/// The fields of the upstream `StakeRemoved` variant.
#[derive(Debug, Clone, Copy)]
pub struct StakeRemoved {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: AccountId32,
    /// The `field_2` field of this event.
    pub field_2: TaoBalance,
    /// The `field_3` field of this event.
    pub field_3: AlphaBalance,
    /// The `field_4` field of this event.
    pub field_4: NetUid,
    /// The `field_5` field of this event.
    pub field_5: u64,
}

/// The fields of the upstream `StakeMoved` variant.
#[derive(Debug, Clone, Copy)]
pub struct StakeMoved {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: AccountId32,
    /// The `field_2` field of this event.
    pub field_2: NetUid,
    /// The `field_3` field of this event.
    pub field_3: AccountId32,
    /// The `field_4` field of this event.
    pub field_4: NetUid,
    /// The `field_5` field of this event.
    pub field_5: TaoBalance,
}

/// The fields of the upstream `WeightsSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct WeightsSet {
    /// The `field_0` field of this event.
    pub field_0: NetUidStorageIndex,
    /// The `field_1` field of this event.
    pub field_1: u16,
}

/// The fields of the upstream `RootWeightsSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct RootWeightsSet {
    /// The `value` field of this event.
    pub value: u16,
}

/// The fields of the upstream `NeuronRegistered` variant.
#[derive(Debug, Clone, Copy)]
pub struct NeuronRegistered {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u16,
    /// The `field_2` field of this event.
    pub field_2: AccountId32,
}
