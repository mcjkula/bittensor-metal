//! The decoded native payloads in this range of SCALE tags.

use crate::registry::primitive_types::h256;
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;
use crate::registry::subtensor_runtime_common::net_uid_storage_index::NetUidStorageIndex;

/// The fields of the upstream `SubnetIdentityRemoved` variant.
#[derive(Debug, Clone, Copy)]
pub struct SubnetIdentityRemoved {
    /// The `value` field of this event.
    pub value: NetUid,
}

/// The fields of the upstream `DissolveNetworkScheduled` variant.
#[derive(Debug, Clone, Copy)]
pub struct DissolveNetworkScheduled {
    /// The `account` field of this event.
    pub account: AccountId32,
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `execution_block` field of this event.
    pub execution_block: u32,
}

/// The fields of the upstream `ColdkeySwapAnnouncementDelaySet` variant.
#[derive(Debug, Clone, Copy)]
pub struct ColdkeySwapAnnouncementDelaySet {
    /// The `value` field of this event.
    pub value: u32,
}

/// The fields of the upstream `ColdkeySwapReannouncementDelaySet` variant.
#[derive(Debug, Clone, Copy)]
pub struct ColdkeySwapReannouncementDelaySet {
    /// The `value` field of this event.
    pub value: u32,
}

/// The fields of the upstream `DissolveNetworkScheduleDurationSet` variant.
#[derive(Debug, Clone, Copy)]
pub struct DissolveNetworkScheduleDurationSet {
    /// The `value` field of this event.
    pub value: u32,
}

/// The fields of the upstream `CRV3WeightsCommitted` variant.
#[derive(Debug, Clone, Copy)]
pub struct Crv3WeightsCommitted {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: NetUidStorageIndex,
    /// The `field_2` field of this event.
    pub field_2: h256::H256,
}

/// The fields of the upstream `WeightsCommitted` variant.
#[derive(Debug, Clone, Copy)]
pub struct WeightsCommitted {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: NetUidStorageIndex,
    /// The `field_2` field of this event.
    pub field_2: h256::H256,
}

/// The fields of the upstream `WeightsRevealed` variant.
#[derive(Debug, Clone, Copy)]
pub struct WeightsRevealed {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: NetUidStorageIndex,
    /// The `field_2` field of this event.
    pub field_2: h256::H256,
}
