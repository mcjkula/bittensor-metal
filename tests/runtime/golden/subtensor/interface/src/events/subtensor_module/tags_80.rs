//! The readers for tags 80 through 95.

use crate::events::subtensor_module::Event;
use crate::events::subtensor_module::payloads_10::{
    ColdkeySwapAnnouncementDelaySet, ColdkeySwapReannouncementDelaySet, Crv3WeightsCommitted,
    DissolveNetworkScheduleDurationSet, DissolveNetworkScheduled, SubnetIdentityRemoved,
    WeightsCommitted, WeightsRevealed,
};
use crate::events::subtensor_module::payloads_11::{
    BatchWeightItemFailed, BatchWeightsCompleted, StakeSwapped, StakeTransferred,
    SubnetOwnerHotkeySet, TransferToggle, WeightsBatchRevealed,
};
use crate::fixed::{self, DecodeError};
use crate::registry::primitive_types::h256;
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::sp_runtime::dispatch_error;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;
use crate::registry::subtensor_runtime_common::net_uid_storage_index::NetUidStorageIndex;
use crate::sequence::{
    pallet_subtensor_pallet_event_view_batch_weights_completed_field0,
    pallet_subtensor_pallet_event_view_weights_batch_revealed_field2,
};

/// Reads the payload of a tag from 80 through 95.
pub(crate) fn read(tag: u8, rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    match tag {
        80 => read_80(rest),
        81 => read_81(rest),
        82 => read_82(rest),
        83 => read_83(rest),
        84 => read_84(rest),
        85 => read_85(rest),
        86 => read_86(rest),
        87 => read_87(rest),
        88 => read_88(rest),
        89 => read_89(rest),
        90 => Ok((Event::BatchCompletedWithErrors, rest)),
        91 => read_91(rest),
        92 => read_92(rest),
        93 => read_93(rest),
        94 => read_94(rest),
        95 => read_95(rest),
        _ => Err(DecodeError::InvalidTag),
    }
}

/// Reads the fields of `SubnetIdentityRemoved`.
fn read_80(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (value, rest) = NetUid::decode(rest)?;
    Ok((Event::SubnetIdentityRemoved(SubnetIdentityRemoved { value }), rest))
}

/// Reads the fields of `DissolveNetworkScheduled`.
fn read_81(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (account, rest) = AccountId32::decode(rest)?;
    let (netuid, rest) = NetUid::decode(rest)?;
    let (execution_block, rest) = fixed::scalar::<u32>(rest)?;
    Ok((
        Event::DissolveNetworkScheduled(DissolveNetworkScheduled {
            account,
            netuid,
            execution_block,
        }),
        rest,
    ))
}

/// Reads the fields of `ColdkeySwapAnnouncementDelaySet`.
fn read_82(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::scalar::<u32>(rest)?;
    Ok((Event::ColdkeySwapAnnouncementDelaySet(ColdkeySwapAnnouncementDelaySet { value }), rest))
}

/// Reads the fields of `ColdkeySwapReannouncementDelaySet`.
fn read_83(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::scalar::<u32>(rest)?;
    Ok((
        Event::ColdkeySwapReannouncementDelaySet(ColdkeySwapReannouncementDelaySet { value }),
        rest,
    ))
}

/// Reads the fields of `DissolveNetworkScheduleDurationSet`.
fn read_84(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::scalar::<u32>(rest)?;
    Ok((
        Event::DissolveNetworkScheduleDurationSet(DissolveNetworkScheduleDurationSet { value }),
        rest,
    ))
}

/// Reads the fields of `CRV3WeightsCommitted`.
fn read_85(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = AccountId32::decode(rest)?;
    let (field_1, rest) = NetUidStorageIndex::decode(rest)?;
    let (field_2, rest) = h256::H256::decode(rest)?;
    Ok((Event::Crv3WeightsCommitted(Crv3WeightsCommitted { field_0, field_1, field_2 }), rest))
}

/// Reads the fields of `WeightsCommitted`.
fn read_86(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = AccountId32::decode(rest)?;
    let (field_1, rest) = NetUidStorageIndex::decode(rest)?;
    let (field_2, rest) = h256::H256::decode(rest)?;
    Ok((Event::WeightsCommitted(WeightsCommitted { field_0, field_1, field_2 }), rest))
}

/// Reads the fields of `WeightsRevealed`.
fn read_87(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = AccountId32::decode(rest)?;
    let (field_1, rest) = NetUidStorageIndex::decode(rest)?;
    let (field_2, rest) = h256::H256::decode(rest)?;
    Ok((Event::WeightsRevealed(WeightsRevealed { field_0, field_1, field_2 }), rest))
}

/// Reads the fields of `WeightsBatchRevealed`.
fn read_88(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = AccountId32::decode(rest)?;
    let (field_1, rest) = NetUid::decode(rest)?;
    let (field_2, rest) =
        pallet_subtensor_pallet_event_view_weights_batch_revealed_field2::Cursor::read_event(rest)?;
    Ok((Event::WeightsBatchRevealed(WeightsBatchRevealed { field_0, field_1, field_2 }), rest))
}

/// Reads the fields of `BatchWeightsCompleted`.
fn read_89(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) =
        pallet_subtensor_pallet_event_view_batch_weights_completed_field0::Cursor::read_event(
            rest,
        )?;
    let (field_1, rest) = AccountId32::decode(rest)?;
    Ok((Event::BatchWeightsCompleted(BatchWeightsCompleted { field_0, field_1 }), rest))
}

/// Reads the fields of `BatchWeightItemFailed`.
fn read_91(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = dispatch_error::read(rest)?;
    Ok((Event::BatchWeightItemFailed(BatchWeightItemFailed { field_0, field_1 }), rest))
}

/// Reads the fields of `StakeTransferred`.
fn read_92(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = AccountId32::decode(rest)?;
    let (field_1, rest) = AccountId32::decode(rest)?;
    let (field_2, rest) = AccountId32::decode(rest)?;
    let (field_3, rest) = NetUid::decode(rest)?;
    let (field_4, rest) = NetUid::decode(rest)?;
    let (field_5, rest) = TaoBalance::decode(rest)?;
    Ok((
        Event::StakeTransferred(StakeTransferred {
            field_0,
            field_1,
            field_2,
            field_3,
            field_4,
            field_5,
        }),
        rest,
    ))
}

/// Reads the fields of `StakeSwapped`.
fn read_93(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = AccountId32::decode(rest)?;
    let (field_1, rest) = AccountId32::decode(rest)?;
    let (field_2, rest) = NetUid::decode(rest)?;
    let (field_3, rest) = NetUid::decode(rest)?;
    let (field_4, rest) = TaoBalance::decode(rest)?;
    Ok((Event::StakeSwapped(StakeSwapped { field_0, field_1, field_2, field_3, field_4 }), rest))
}

/// Reads the fields of `TransferToggle`.
fn read_94(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = fixed::boolean(rest)?;
    Ok((Event::TransferToggle(TransferToggle { field_0, field_1 }), rest))
}

/// Reads the fields of `SubnetOwnerHotkeySet`.
fn read_95(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = AccountId32::decode(rest)?;
    Ok((Event::SubnetOwnerHotkeySet(SubnetOwnerHotkeySet { field_0, field_1 }), rest))
}
