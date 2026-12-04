//! The decoded native payloads in this range of SCALE tags.

use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::sp_runtime::dispatch_error::DispatchError;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;
use crate::sequence::{
    pallet_subtensor_pallet_event_view_batch_weights_completed_field0,
    pallet_subtensor_pallet_event_view_weights_batch_revealed_field2,
};

/// The fields of the upstream `WeightsBatchRevealed` variant.
#[derive(Debug, Clone, Copy)]
pub struct WeightsBatchRevealed<'input> {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: NetUid,
    /// The `field_2` field of this event.
    pub field_2: pallet_subtensor_pallet_event_view_weights_batch_revealed_field2::Cursor<'input>,
}

/// The fields of the upstream `BatchWeightsCompleted` variant.
#[derive(Debug, Clone, Copy)]
pub struct BatchWeightsCompleted<'input> {
    /// The `field_0` field of this event.
    pub field_0: pallet_subtensor_pallet_event_view_batch_weights_completed_field0::Cursor<'input>,
    /// The `field_1` field of this event.
    pub field_1: AccountId32,
}

/// The fields of the upstream `BatchWeightItemFailed` variant.
#[derive(Debug, Clone, Copy)]
pub struct BatchWeightItemFailed {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: DispatchError,
}

/// The fields of the upstream `StakeTransferred` variant.
#[derive(Debug, Clone, Copy)]
pub struct StakeTransferred {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: AccountId32,
    /// The `field_2` field of this event.
    pub field_2: AccountId32,
    /// The `field_3` field of this event.
    pub field_3: NetUid,
    /// The `field_4` field of this event.
    pub field_4: NetUid,
    /// The `field_5` field of this event.
    pub field_5: TaoBalance,
}

/// The fields of the upstream `StakeSwapped` variant.
#[derive(Debug, Clone, Copy)]
pub struct StakeSwapped {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: AccountId32,
    /// The `field_2` field of this event.
    pub field_2: NetUid,
    /// The `field_3` field of this event.
    pub field_3: NetUid,
    /// The `field_4` field of this event.
    pub field_4: TaoBalance,
}

/// The fields of the upstream `TransferToggle` variant.
#[derive(Debug, Clone, Copy)]
pub struct TransferToggle {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u8,
}

/// The fields of the upstream `SubnetOwnerHotkeySet` variant.
#[derive(Debug, Clone, Copy)]
pub struct SubnetOwnerHotkeySet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: AccountId32,
}
