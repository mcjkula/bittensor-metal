//! The readers for tags 48 through 63.

use crate::events::subtensor_module::Event;
use crate::events::subtensor_module::payloads_6::{
    ChildKeyTakeSet, MaxChildKeyTakeSet, PowRegistrationAllowed, RaoRecycledForRegistrationSet,
    RegistrationAllowed, StakeThresholdSet, Sudid, TempoSet,
};
use crate::events::subtensor_module::payloads_7::{
    AdjustmentAlphaSet, Faucet, NetworkImmunityPeriodSet, NetworkMinLockCostSet,
    NetworkRateLimitSet, StartCallDelaySet, SubnetLimitSet, SubnetOwnerCutSet,
};
use crate::fixed::{self, DecodeError};
use crate::registry::sp_arithmetic::per_things::per_u16::PerU16;
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;
use crate::registry::variants::pallet_subtensor_pallet_event_view_sudid;

/// Reads the payload of a tag from 48 through 63.
pub(crate) fn read(tag: u8, rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    match tag {
        48 => read_48(rest),
        49 => read_49(rest),
        50 => read_50(rest),
        51 => read_51(rest),
        52 => read_52(rest),
        53 => read_53(rest),
        54 => read_54(rest),
        55 => read_55(rest),
        56 => read_56(rest),
        57 => read_57(rest),
        58 => read_58(rest),
        59 => read_59(rest),
        60 => read_60(rest),
        61 => read_61(rest),
        62 => read_62(rest),
        63 => read_63(rest),
        _ => Err(DecodeError::InvalidTag),
    }
}

/// Reads the fields of `MaxChildKeyTakeSet`.
fn read_48(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (value, rest) = PerU16::decode(rest)?;
    Ok((Event::MaxChildKeyTakeSet(MaxChildKeyTakeSet { value }), rest))
}

/// Reads the fields of `ChildKeyTakeSet`.
fn read_49(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = AccountId32::decode(rest)?;
    let (field_1, rest) = PerU16::decode(rest)?;
    Ok((Event::ChildKeyTakeSet(ChildKeyTakeSet { field_0, field_1 }), rest))
}

/// Reads the fields of `Sudid`.
fn read_50(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (value, rest) = pallet_subtensor_pallet_event_view_sudid::read(rest)?;
    Ok((Event::Sudid(Sudid { value }), rest))
}

/// Reads the fields of `RegistrationAllowed`.
fn read_51(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = fixed::boolean(rest)?;
    Ok((Event::RegistrationAllowed(RegistrationAllowed { field_0, field_1 }), rest))
}

/// Reads the fields of `PowRegistrationAllowed`.
fn read_52(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = fixed::boolean(rest)?;
    Ok((Event::PowRegistrationAllowed(PowRegistrationAllowed { field_0, field_1 }), rest))
}

/// Reads the fields of `TempoSet`.
fn read_53(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = fixed::scalar::<u16>(rest)?;
    Ok((Event::TempoSet(TempoSet { field_0, field_1 }), rest))
}

/// Reads the fields of `RAORecycledForRegistrationSet`.
fn read_54(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = TaoBalance::decode(rest)?;
    Ok((
        Event::RaoRecycledForRegistrationSet(RaoRecycledForRegistrationSet { field_0, field_1 }),
        rest,
    ))
}

/// Reads the fields of `StakeThresholdSet`.
fn read_55(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::scalar::<u64>(rest)?;
    Ok((Event::StakeThresholdSet(StakeThresholdSet { value }), rest))
}

/// Reads the fields of `AdjustmentAlphaSet`.
fn read_56(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = fixed::scalar::<u64>(rest)?;
    Ok((Event::AdjustmentAlphaSet(AdjustmentAlphaSet { field_0, field_1 }), rest))
}

/// Reads the fields of `Faucet`.
fn read_57(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = AccountId32::decode(rest)?;
    let (field_1, rest) = fixed::scalar::<u64>(rest)?;
    Ok((Event::Faucet(Faucet { field_0, field_1 }), rest))
}

/// Reads the fields of `SubnetOwnerCutSet`.
fn read_58(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::scalar::<u16>(rest)?;
    Ok((Event::SubnetOwnerCutSet(SubnetOwnerCutSet { value }), rest))
}

/// Reads the fields of `NetworkRateLimitSet`.
fn read_59(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::scalar::<u64>(rest)?;
    Ok((Event::NetworkRateLimitSet(NetworkRateLimitSet { value }), rest))
}

/// Reads the fields of `NetworkImmunityPeriodSet`.
fn read_60(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::scalar::<u64>(rest)?;
    Ok((Event::NetworkImmunityPeriodSet(NetworkImmunityPeriodSet { value }), rest))
}

/// Reads the fields of `StartCallDelaySet`.
fn read_61(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::scalar::<u64>(rest)?;
    Ok((Event::StartCallDelaySet(StartCallDelaySet { value }), rest))
}

/// Reads the fields of `NetworkMinLockCostSet`.
fn read_62(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (value, rest) = TaoBalance::decode(rest)?;
    Ok((Event::NetworkMinLockCostSet(NetworkMinLockCostSet { value }), rest))
}

/// Reads the fields of `SubnetLimitSet`.
fn read_63(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::scalar::<u16>(rest)?;
    Ok((Event::SubnetLimitSet(SubnetLimitSet { value }), rest))
}
