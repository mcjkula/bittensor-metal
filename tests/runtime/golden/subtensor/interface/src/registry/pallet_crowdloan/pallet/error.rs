//! The type `Crowdloan` pallet error.

use crate::fixed::{self, DecodeError};

/// An error of the `Crowdloan` pallet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Kind {
    /// The upstream `DepositTooLow` variant.
    DepositTooLow = 0,
    /// The upstream `CapTooLow` variant.
    CapTooLow = 1,
    /// The upstream `MinimumContributionTooLow` variant.
    MinimumContributionTooLow = 2,
    /// The upstream `CannotEndInPast` variant.
    CannotEndInPast = 3,
    /// The upstream `BlockDurationTooShort` variant.
    BlockDurationTooShort = 4,
    /// The upstream `BlockDurationTooLong` variant.
    BlockDurationTooLong = 5,
    /// The upstream `InsufficientBalance` variant.
    InsufficientBalance = 6,
    /// The upstream `Overflow` variant.
    Overflow = 7,
    /// The upstream `InvalidCrowdloanId` variant.
    InvalidCrowdloanId = 8,
    /// The upstream `CapRaised` variant.
    CapRaised = 9,
    /// The upstream `ContributionPeriodEnded` variant.
    ContributionPeriodEnded = 10,
    /// The upstream `ContributionTooLow` variant.
    ContributionTooLow = 11,
    /// The upstream `InvalidOrigin` variant.
    InvalidOrigin = 12,
    /// The upstream `AlreadyFinalized` variant.
    AlreadyFinalized = 13,
    /// The upstream `AlreadyFinalizing` variant.
    AlreadyFinalizing = 14,
    /// The upstream `ContributionPeriodNotEnded` variant.
    ContributionPeriodNotEnded = 15,
    /// The upstream `NoContribution` variant.
    NoContribution = 16,
    /// The upstream `CapNotRaised` variant.
    CapNotRaised = 17,
    /// The upstream `Underflow` variant.
    Underflow = 18,
    /// The upstream `CallUnavailable` variant.
    CallUnavailable = 19,
    /// The upstream `NotReadyToDissolve` variant.
    NotReadyToDissolve = 20,
    /// The upstream `DepositCannotBeWithdrawn` variant.
    DepositCannotBeWithdrawn = 21,
    /// The upstream `MaxContributorsReached` variant.
    MaxContributorsReached = 22,
    /// The upstream `InvalidFinalizationConfig` variant.
    InvalidFinalizationConfig = 23,
    /// The upstream `MaxContributionReached` variant.
    MaxContributionReached = 24,
    /// The upstream `MaximumContributionTooLow` variant.
    MaximumContributionTooLow = 25,
    /// The upstream `MinimumContributionTooHigh` variant.
    MinimumContributionTooHigh = 26,
    /// The upstream `FundsNotSettled` variant.
    FundsNotSettled = 27,
}

const _: () = assert!(size_of::<Kind>() == 1 && align_of::<Kind>() == 1, "one SCALE tag byte");

impl Kind {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::DepositTooLow,
            1 => Self::CapTooLow,
            2 => Self::MinimumContributionTooLow,
            3 => Self::CannotEndInPast,
            4 => Self::BlockDurationTooShort,
            5 => Self::BlockDurationTooLong,
            6 => Self::InsufficientBalance,
            7 => Self::Overflow,
            8 => Self::InvalidCrowdloanId,
            9 => Self::CapRaised,
            10 => Self::ContributionPeriodEnded,
            11 => Self::ContributionTooLow,
            12 => Self::InvalidOrigin,
            13 => Self::AlreadyFinalized,
            14 => Self::AlreadyFinalizing,
            15 => Self::ContributionPeriodNotEnded,
            16 => Self::NoContribution,
            17 => Self::CapNotRaised,
            18 => Self::Underflow,
            19 => Self::CallUnavailable,
            20 => Self::NotReadyToDissolve,
            21 => Self::DepositCannotBeWithdrawn,
            22 => Self::MaxContributorsReached,
            23 => Self::InvalidFinalizationConfig,
            24 => Self::MaxContributionReached,
            25 => Self::MaximumContributionTooLow,
            26 => Self::MinimumContributionTooHigh,
            27 => Self::FundsNotSettled,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}
