//! The readers for tags 0 through 15.

use crate::events::subtensor_module::Event;
use crate::events::subtensor_module::payloads_0::{
    NetworkAdded, NetworkRemoved, NeuronRegistered, RootWeightsSet, StakeAdded, StakeMoved,
    StakeRemoved, WeightsSet,
};
use crate::events::subtensor_module::payloads_1::{
    AdjustmentIntervalSet, BulkBalancesSet, BulkNeuronsRegistered, DifficultySet,
    MaxAllowedUidsSet, MaxRegistrationsPerBlockSet, MaxWeightLimitSet, RegistrationPerIntervalSet,
};
use crate::fixed::{self, DecodeError};
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::currency::alpha_balance::AlphaBalance;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;
use crate::registry::subtensor_runtime_common::net_uid_storage_index::NetUidStorageIndex;

/// Reads the payload of a tag from 0 through 15.
pub(crate) fn read(tag: u8, rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    match tag {
        0 => read_0(rest),
        1 => read_1(rest),
        2 => read_2(rest),
        3 => read_3(rest),
        4 => read_4(rest),
        5 => read_5(rest),
        6 => read_6(rest),
        7 => read_7(rest),
        8 => read_8(rest),
        9 => read_9(rest),
        10 => read_10(rest),
        11 => read_11(rest),
        12 => read_12(rest),
        13 => read_13(rest),
        14 => read_14(rest),
        15 => read_15(rest),
        _ => Err(DecodeError::InvalidTag),
    }
}

/// Reads the fields of `NetworkAdded`.
fn read_0(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = fixed::scalar::<u16>(rest)?;
    Ok((Event::NetworkAdded(NetworkAdded { field_0, field_1 }), rest))
}

/// Reads the fields of `NetworkRemoved`.
fn read_1(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (value, rest) = NetUid::decode(rest)?;
    Ok((Event::NetworkRemoved(NetworkRemoved { value }), rest))
}

/// Reads the fields of `StakeAdded`.
fn read_2(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = AccountId32::decode(rest)?;
    let (field_1, rest) = AccountId32::decode(rest)?;
    let (field_2, rest) = TaoBalance::decode(rest)?;
    let (field_3, rest) = AlphaBalance::decode(rest)?;
    let (field_4, rest) = NetUid::decode(rest)?;
    let (field_5, rest) = fixed::scalar::<u64>(rest)?;
    Ok((
        Event::StakeAdded(StakeAdded { field_0, field_1, field_2, field_3, field_4, field_5 }),
        rest,
    ))
}

/// Reads the fields of `StakeRemoved`.
fn read_3(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = AccountId32::decode(rest)?;
    let (field_1, rest) = AccountId32::decode(rest)?;
    let (field_2, rest) = TaoBalance::decode(rest)?;
    let (field_3, rest) = AlphaBalance::decode(rest)?;
    let (field_4, rest) = NetUid::decode(rest)?;
    let (field_5, rest) = fixed::scalar::<u64>(rest)?;
    Ok((
        Event::StakeRemoved(StakeRemoved { field_0, field_1, field_2, field_3, field_4, field_5 }),
        rest,
    ))
}

/// Reads the fields of `StakeMoved`.
fn read_4(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = AccountId32::decode(rest)?;
    let (field_1, rest) = AccountId32::decode(rest)?;
    let (field_2, rest) = NetUid::decode(rest)?;
    let (field_3, rest) = AccountId32::decode(rest)?;
    let (field_4, rest) = NetUid::decode(rest)?;
    let (field_5, rest) = TaoBalance::decode(rest)?;
    Ok((
        Event::StakeMoved(StakeMoved { field_0, field_1, field_2, field_3, field_4, field_5 }),
        rest,
    ))
}

/// Reads the fields of `WeightsSet`.
fn read_5(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUidStorageIndex::decode(rest)?;
    let (field_1, rest) = fixed::scalar::<u16>(rest)?;
    Ok((Event::WeightsSet(WeightsSet { field_0, field_1 }), rest))
}

/// Reads the fields of `RootWeightsSet`.
fn read_6(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::scalar::<u16>(rest)?;
    Ok((Event::RootWeightsSet(RootWeightsSet { value }), rest))
}

/// Reads the fields of `NeuronRegistered`.
fn read_7(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = fixed::scalar::<u16>(rest)?;
    let (field_2, rest) = AccountId32::decode(rest)?;
    Ok((Event::NeuronRegistered(NeuronRegistered { field_0, field_1, field_2 }), rest))
}

/// Reads the fields of `BulkNeuronsRegistered`.
fn read_8(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = fixed::scalar::<u16>(rest)?;
    let (field_1, rest) = fixed::scalar::<u16>(rest)?;
    Ok((Event::BulkNeuronsRegistered(BulkNeuronsRegistered { field_0, field_1 }), rest))
}

/// Reads the fields of `BulkBalancesSet`.
fn read_9(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = fixed::scalar::<u16>(rest)?;
    let (field_1, rest) = fixed::scalar::<u16>(rest)?;
    Ok((Event::BulkBalancesSet(BulkBalancesSet { field_0, field_1 }), rest))
}

/// Reads the fields of `MaxAllowedUidsSet`.
fn read_10(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = fixed::scalar::<u16>(rest)?;
    Ok((Event::MaxAllowedUidsSet(MaxAllowedUidsSet { field_0, field_1 }), rest))
}

/// Reads the fields of `MaxWeightLimitSet`.
fn read_11(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = fixed::scalar::<u16>(rest)?;
    Ok((Event::MaxWeightLimitSet(MaxWeightLimitSet { field_0, field_1 }), rest))
}

/// Reads the fields of `DifficultySet`.
fn read_12(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = fixed::scalar::<u64>(rest)?;
    Ok((Event::DifficultySet(DifficultySet { field_0, field_1 }), rest))
}

/// Reads the fields of `AdjustmentIntervalSet`.
fn read_13(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = fixed::scalar::<u16>(rest)?;
    Ok((Event::AdjustmentIntervalSet(AdjustmentIntervalSet { field_0, field_1 }), rest))
}

/// Reads the fields of `RegistrationPerIntervalSet`.
fn read_14(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = fixed::scalar::<u16>(rest)?;
    Ok((Event::RegistrationPerIntervalSet(RegistrationPerIntervalSet { field_0, field_1 }), rest))
}

/// Reads the fields of `MaxRegistrationsPerBlockSet`.
fn read_15(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = fixed::scalar::<u16>(rest)?;
    Ok((Event::MaxRegistrationsPerBlockSet(MaxRegistrationsPerBlockSet { field_0, field_1 }), rest))
}
