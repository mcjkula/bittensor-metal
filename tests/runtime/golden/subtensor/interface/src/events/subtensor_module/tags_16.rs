//! The readers for tags 16 through 31.

use crate::events::subtensor_module::Event;
use crate::events::subtensor_module::payloads_2::{
    ActivityCutoffSet, AlphaSigmoidSteepnessSet, KappaSet, MinAllowedWeightSet, RhoSet,
    ScalingLawPowerSet, ValidatorPruneLenSet, WeightsSetRateLimitSet,
};
use crate::events::subtensor_module::payloads_3::{
    AxonServed, BondsMovingAverageSet, BondsPenaltySet, BondsResetOnSet, DelegateAdded,
    ImmunityPeriodSet, MaxAllowedValidatorsSet, PrometheusServed,
};
use crate::fixed::{self, DecodeError};
use crate::registry::sp_arithmetic::per_things::per_u16::PerU16;
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// Reads the payload of a tag from 16 through 31.
pub(crate) fn read(tag: u8, rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    match tag {
        16 => read_16(rest),
        17 => read_17(rest),
        18 => read_18(rest),
        19 => read_19(rest),
        20 => read_20(rest),
        21 => read_21(rest),
        22 => read_22(rest),
        23 => read_23(rest),
        24 => read_24(rest),
        25 => read_25(rest),
        26 => read_26(rest),
        27 => read_27(rest),
        28 => read_28(rest),
        29 => read_29(rest),
        30 => read_30(rest),
        31 => read_31(rest),
        _ => Err(DecodeError::InvalidTag),
    }
}

/// Reads the fields of `ActivityCutoffSet`.
fn read_16(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = fixed::scalar::<u16>(rest)?;
    Ok((Event::ActivityCutoffSet(ActivityCutoffSet { field_0, field_1 }), rest))
}

/// Reads the fields of `RhoSet`.
fn read_17(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = fixed::scalar::<u16>(rest)?;
    Ok((Event::RhoSet(RhoSet { field_0, field_1 }), rest))
}

/// Reads the fields of `AlphaSigmoidSteepnessSet`.
fn read_18(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = fixed::scalar::<i16>(rest)?;
    Ok((Event::AlphaSigmoidSteepnessSet(AlphaSigmoidSteepnessSet { field_0, field_1 }), rest))
}

/// Reads the fields of `KappaSet`.
fn read_19(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = fixed::scalar::<u16>(rest)?;
    Ok((Event::KappaSet(KappaSet { field_0, field_1 }), rest))
}

/// Reads the fields of `MinAllowedWeightSet`.
fn read_20(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = fixed::scalar::<u16>(rest)?;
    Ok((Event::MinAllowedWeightSet(MinAllowedWeightSet { field_0, field_1 }), rest))
}

/// Reads the fields of `ValidatorPruneLenSet`.
fn read_21(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = fixed::scalar::<u64>(rest)?;
    Ok((Event::ValidatorPruneLenSet(ValidatorPruneLenSet { field_0, field_1 }), rest))
}

/// Reads the fields of `ScalingLawPowerSet`.
fn read_22(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = fixed::scalar::<u16>(rest)?;
    Ok((Event::ScalingLawPowerSet(ScalingLawPowerSet { field_0, field_1 }), rest))
}

/// Reads the fields of `WeightsSetRateLimitSet`.
fn read_23(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = fixed::scalar::<u64>(rest)?;
    Ok((Event::WeightsSetRateLimitSet(WeightsSetRateLimitSet { field_0, field_1 }), rest))
}

/// Reads the fields of `ImmunityPeriodSet`.
fn read_24(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = fixed::scalar::<u16>(rest)?;
    Ok((Event::ImmunityPeriodSet(ImmunityPeriodSet { field_0, field_1 }), rest))
}

/// Reads the fields of `BondsMovingAverageSet`.
fn read_25(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = fixed::scalar::<u64>(rest)?;
    Ok((Event::BondsMovingAverageSet(BondsMovingAverageSet { field_0, field_1 }), rest))
}

/// Reads the fields of `BondsPenaltySet`.
fn read_26(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = fixed::scalar::<u16>(rest)?;
    Ok((Event::BondsPenaltySet(BondsPenaltySet { field_0, field_1 }), rest))
}

/// Reads the fields of `BondsResetOnSet`.
fn read_27(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = fixed::boolean(rest)?;
    Ok((Event::BondsResetOnSet(BondsResetOnSet { field_0, field_1 }), rest))
}

/// Reads the fields of `MaxAllowedValidatorsSet`.
fn read_28(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = fixed::scalar::<u16>(rest)?;
    Ok((Event::MaxAllowedValidatorsSet(MaxAllowedValidatorsSet { field_0, field_1 }), rest))
}

/// Reads the fields of `AxonServed`.
fn read_29(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = AccountId32::decode(rest)?;
    Ok((Event::AxonServed(AxonServed { field_0, field_1 }), rest))
}

/// Reads the fields of `PrometheusServed`.
fn read_30(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = AccountId32::decode(rest)?;
    Ok((Event::PrometheusServed(PrometheusServed { field_0, field_1 }), rest))
}

/// Reads the fields of `DelegateAdded`.
fn read_31(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = AccountId32::decode(rest)?;
    let (field_1, rest) = AccountId32::decode(rest)?;
    let (field_2, rest) = PerU16::decode(rest)?;
    Ok((Event::DelegateAdded(DelegateAdded { field_0, field_1, field_2 }), rest))
}
