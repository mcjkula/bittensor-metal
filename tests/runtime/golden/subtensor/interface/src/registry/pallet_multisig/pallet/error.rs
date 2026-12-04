//! The type `Multisig` pallet error.

use crate::fixed::{self, DecodeError};

/// An error of the `Multisig` pallet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Kind {
    /// The upstream `MinimumThreshold` variant.
    MinimumThreshold = 0,
    /// The upstream `AlreadyApproved` variant.
    AlreadyApproved = 1,
    /// The upstream `NoApprovalsNeeded` variant.
    NoApprovalsNeeded = 2,
    /// The upstream `TooFewSignatories` variant.
    TooFewSignatories = 3,
    /// The upstream `TooManySignatories` variant.
    TooManySignatories = 4,
    /// The upstream `SignatoriesOutOfOrder` variant.
    SignatoriesOutOfOrder = 5,
    /// The upstream `SenderInSignatories` variant.
    SenderInSignatories = 6,
    /// The upstream `NotFound` variant.
    NotFound = 7,
    /// The upstream `NotOwner` variant.
    NotOwner = 8,
    /// The upstream `NoTimepoint` variant.
    NoTimepoint = 9,
    /// The upstream `WrongTimepoint` variant.
    InvalidTimepoint = 10,
    /// The upstream `UnexpectedTimepoint` variant.
    UnexpectedTimepoint = 11,
    /// The upstream `MaxWeightTooLow` variant.
    MaxWeightTooLow = 12,
    /// The upstream `AlreadyStored` variant.
    AlreadyStored = 13,
    /// The upstream `SafeDerivationFailed` variant.
    InvalidSafeDerivation = 14,
    /// The upstream `InvalidSafeAccountId` variant.
    InvalidSafeAccountId = 15,
    /// The upstream `ThresholdTooHigh` variant.
    ThresholdTooHigh = 16,
}

const _: () = assert!(size_of::<Kind>() == 1 && align_of::<Kind>() == 1, "one SCALE tag byte");

impl Kind {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::MinimumThreshold,
            1 => Self::AlreadyApproved,
            2 => Self::NoApprovalsNeeded,
            3 => Self::TooFewSignatories,
            4 => Self::TooManySignatories,
            5 => Self::SignatoriesOutOfOrder,
            6 => Self::SenderInSignatories,
            7 => Self::NotFound,
            8 => Self::NotOwner,
            9 => Self::NoTimepoint,
            10 => Self::InvalidTimepoint,
            11 => Self::UnexpectedTimepoint,
            12 => Self::MaxWeightTooLow,
            13 => Self::AlreadyStored,
            14 => Self::InvalidSafeDerivation,
            15 => Self::InvalidSafeAccountId,
            16 => Self::ThresholdTooHigh,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}
