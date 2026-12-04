//! The events of the `Crowdloan` pallet.

use crate::fixed::{self, DecodeError};
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::currency::tao_balance::{self, TaoBalance};

/// The events of the `Crowdloan` pallet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// The upstream `Created` variant.
    Created {
        /// The `crowdloan_id` field of this event.
        crowdloan_id: u32,
        /// The `creator` field of this event.
        creator: AccountId32,
        /// The `end` field of this event.
        end: u32,
        /// The `cap` field of this event.
        cap: TaoBalance,
    },
    /// The upstream `Contributed` variant.
    Contributed {
        /// The `crowdloan_id` field of this event.
        crowdloan_id: u32,
        /// The `contributor` field of this event.
        contributor: AccountId32,
        /// The `amount` field of this event.
        amount: TaoBalance,
    },
    /// The upstream `Withdrew` variant.
    Withdrew {
        /// The `crowdloan_id` field of this event.
        crowdloan_id: u32,
        /// The `contributor` field of this event.
        contributor: AccountId32,
        /// The `amount` field of this event.
        amount: TaoBalance,
    },
    /// The upstream `PartiallyRefunded` variant.
    PartiallyRefunded {
        /// The `crowdloan_id` field of this event.
        crowdloan_id: u32,
    },
    /// The upstream `AllRefunded` variant.
    AllRefunded {
        /// The `crowdloan_id` field of this event.
        crowdloan_id: u32,
    },
    /// The upstream `Finalized` variant.
    Finalized {
        /// The `crowdloan_id` field of this event.
        crowdloan_id: u32,
    },
    /// The upstream `Dissolved` variant.
    Dissolved {
        /// The `crowdloan_id` field of this event.
        crowdloan_id: u32,
    },
    /// The upstream `MinContributionUpdated` variant.
    MinContributionUpdated {
        /// The `crowdloan_id` field of this event.
        crowdloan_id: u32,
        /// The `new_min_contribution` field of this event.
        new_min_contribution: TaoBalance,
    },
    /// The upstream `EndUpdated` variant.
    EndUpdated {
        /// The `crowdloan_id` field of this event.
        crowdloan_id: u32,
        /// The `new_end` field of this event.
        new_end: u32,
    },
    /// The upstream `CapUpdated` variant.
    CapUpdated {
        /// The `crowdloan_id` field of this event.
        crowdloan_id: u32,
        /// The `new_cap` field of this event.
        new_cap: TaoBalance,
    },
    /// The upstream `MaxContributionUpdated` variant.
    MaxContributionUpdated {
        /// The `crowdloan_id` field of this event.
        crowdloan_id: u32,
        /// The `new_max_contribution` field of this event.
        new_max_contribution: Option<TaoBalance>,
    },
}

/// Decodes the complete SCALE event.
pub fn decode(encoded: &[u8]) -> Result<Event, DecodeError> {
    fixed::complete(encoded, read)
}

/// Reads the tagged value at the front of the encoding.
pub fn read(input: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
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
        _ => Err(DecodeError::InvalidTag),
    }
}

/// Reads the fields of `Created`.
fn read_0(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (crowdloan_id, rest) = fixed::scalar::<u32>(rest)?;
    let (creator, rest) = AccountId32::decode(rest)?;
    let (end, rest) = fixed::scalar::<u32>(rest)?;
    let (cap, rest) = TaoBalance::decode(rest)?;
    Ok((Event::Created { crowdloan_id, creator, end, cap }, rest))
}

/// Reads the fields of `Contributed`.
fn read_1(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (crowdloan_id, rest) = fixed::scalar::<u32>(rest)?;
    let (contributor, rest) = AccountId32::decode(rest)?;
    let (amount, rest) = TaoBalance::decode(rest)?;
    Ok((Event::Contributed { crowdloan_id, contributor, amount }, rest))
}

/// Reads the fields of `Withdrew`.
fn read_2(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (crowdloan_id, rest) = fixed::scalar::<u32>(rest)?;
    let (contributor, rest) = AccountId32::decode(rest)?;
    let (amount, rest) = TaoBalance::decode(rest)?;
    Ok((Event::Withdrew { crowdloan_id, contributor, amount }, rest))
}

/// Reads the fields of `PartiallyRefunded`.
fn read_3(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (crowdloan_id, rest) = fixed::scalar::<u32>(rest)?;
    Ok((Event::PartiallyRefunded { crowdloan_id }, rest))
}

/// Reads the fields of `AllRefunded`.
fn read_4(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (crowdloan_id, rest) = fixed::scalar::<u32>(rest)?;
    Ok((Event::AllRefunded { crowdloan_id }, rest))
}

/// Reads the fields of `Finalized`.
fn read_5(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (crowdloan_id, rest) = fixed::scalar::<u32>(rest)?;
    Ok((Event::Finalized { crowdloan_id }, rest))
}

/// Reads the fields of `Dissolved`.
fn read_6(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (crowdloan_id, rest) = fixed::scalar::<u32>(rest)?;
    Ok((Event::Dissolved { crowdloan_id }, rest))
}

/// Reads the fields of `MinContributionUpdated`.
fn read_7(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (crowdloan_id, rest) = fixed::scalar::<u32>(rest)?;
    let (new_min_contribution, rest) = TaoBalance::decode(rest)?;
    Ok((Event::MinContributionUpdated { crowdloan_id, new_min_contribution }, rest))
}

/// Reads the fields of `EndUpdated`.
fn read_8(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (crowdloan_id, rest) = fixed::scalar::<u32>(rest)?;
    let (new_end, rest) = fixed::scalar::<u32>(rest)?;
    Ok((Event::EndUpdated { crowdloan_id, new_end }, rest))
}

/// Reads the fields of `CapUpdated`.
fn read_9(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (crowdloan_id, rest) = fixed::scalar::<u32>(rest)?;
    let (new_cap, rest) = TaoBalance::decode(rest)?;
    Ok((Event::CapUpdated { crowdloan_id, new_cap }, rest))
}

/// Reads the fields of `MaxContributionUpdated`.
fn read_10(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (crowdloan_id, rest) = fixed::scalar::<u32>(rest)?;
    let (new_max_contribution, rest) = tao_balance::read_optional(rest)?;
    Ok((Event::MaxContributionUpdated { crowdloan_id, new_max_contribution }, rest))
}
