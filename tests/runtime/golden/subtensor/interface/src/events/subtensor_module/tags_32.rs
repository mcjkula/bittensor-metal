//! The readers for tags 32 through 47.

use crate::events::subtensor_module::Event;
use crate::events::subtensor_module::payloads_4::{
    BurnSet, DefaultTakeSet, MaxBurnSet, MaxDifficultySet, MinBurnSet, MinDifficultySet,
    ServingRateLimitSet, WeightsVersionKeySet,
};
use crate::events::subtensor_module::payloads_5::{
    AdminFreezeWindowSet, MaxEpochsPerBlockSet, MinChildKeyTakePerSubnetSet, MinChildKeyTakeSet,
    OwnerHyperparamRateLimitSet, TxChildKeyTakeRateLimitSet, TxDelegateTakeRateLimitSet,
    TxRateLimitSet,
};
use crate::fixed::{self, DecodeError};
use crate::registry::sp_arithmetic::per_things::per_u16::PerU16;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// Reads the payload of a tag from 32 through 47.
pub(crate) fn read(tag: u8, rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    match tag {
        32 => read_32(rest),
        33 => read_33(rest),
        34 => read_34(rest),
        35 => read_35(rest),
        36 => read_36(rest),
        37 => read_37(rest),
        38 => read_38(rest),
        39 => read_39(rest),
        40 => read_40(rest),
        41 => read_41(rest),
        42 => read_42(rest),
        43 => read_43(rest),
        44 => read_44(rest),
        45 => read_45(rest),
        46 => read_46(rest),
        47 => read_47(rest),
        _ => Err(DecodeError::InvalidTag),
    }
}

/// Reads the fields of `DefaultTakeSet`.
fn read_32(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (value, rest) = PerU16::decode(rest)?;
    Ok((Event::DefaultTakeSet(DefaultTakeSet { value }), rest))
}

/// Reads the fields of `WeightsVersionKeySet`.
fn read_33(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = fixed::scalar::<u64>(rest)?;
    Ok((Event::WeightsVersionKeySet(WeightsVersionKeySet { field_0, field_1 }), rest))
}

/// Reads the fields of `MinDifficultySet`.
fn read_34(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = fixed::scalar::<u64>(rest)?;
    Ok((Event::MinDifficultySet(MinDifficultySet { field_0, field_1 }), rest))
}

/// Reads the fields of `MaxDifficultySet`.
fn read_35(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = fixed::scalar::<u64>(rest)?;
    Ok((Event::MaxDifficultySet(MaxDifficultySet { field_0, field_1 }), rest))
}

/// Reads the fields of `ServingRateLimitSet`.
fn read_36(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = fixed::scalar::<u64>(rest)?;
    Ok((Event::ServingRateLimitSet(ServingRateLimitSet { field_0, field_1 }), rest))
}

/// Reads the fields of `BurnSet`.
fn read_37(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = TaoBalance::decode(rest)?;
    Ok((Event::BurnSet(BurnSet { field_0, field_1 }), rest))
}

/// Reads the fields of `MaxBurnSet`.
fn read_38(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = TaoBalance::decode(rest)?;
    Ok((Event::MaxBurnSet(MaxBurnSet { field_0, field_1 }), rest))
}

/// Reads the fields of `MinBurnSet`.
fn read_39(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = TaoBalance::decode(rest)?;
    Ok((Event::MinBurnSet(MinBurnSet { field_0, field_1 }), rest))
}

/// Reads the fields of `MaxEpochsPerBlockSet`.
fn read_40(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::scalar::<u8>(rest)?;
    Ok((Event::MaxEpochsPerBlockSet(MaxEpochsPerBlockSet { value }), rest))
}

/// Reads the fields of `TxRateLimitSet`.
fn read_41(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::scalar::<u64>(rest)?;
    Ok((Event::TxRateLimitSet(TxRateLimitSet { value }), rest))
}

/// Reads the fields of `TxDelegateTakeRateLimitSet`.
fn read_42(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::scalar::<u64>(rest)?;
    Ok((Event::TxDelegateTakeRateLimitSet(TxDelegateTakeRateLimitSet { value }), rest))
}

/// Reads the fields of `TxChildKeyTakeRateLimitSet`.
fn read_43(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::scalar::<u64>(rest)?;
    Ok((Event::TxChildKeyTakeRateLimitSet(TxChildKeyTakeRateLimitSet { value }), rest))
}

/// Reads the fields of `AdminFreezeWindowSet`.
fn read_44(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::scalar::<u16>(rest)?;
    Ok((Event::AdminFreezeWindowSet(AdminFreezeWindowSet { value }), rest))
}

/// Reads the fields of `OwnerHyperparamRateLimitSet`.
fn read_45(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::scalar::<u16>(rest)?;
    Ok((Event::OwnerHyperparamRateLimitSet(OwnerHyperparamRateLimitSet { value }), rest))
}

/// Reads the fields of `MinChildKeyTakeSet`.
fn read_46(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (value, rest) = PerU16::decode(rest)?;
    Ok((Event::MinChildKeyTakeSet(MinChildKeyTakeSet { value }), rest))
}

/// Reads the fields of `MinChildKeyTakePerSubnetSet`.
fn read_47(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = PerU16::decode(rest)?;
    Ok((Event::MinChildKeyTakePerSubnetSet(MinChildKeyTakePerSubnetSet { field_0, field_1 }), rest))
}
