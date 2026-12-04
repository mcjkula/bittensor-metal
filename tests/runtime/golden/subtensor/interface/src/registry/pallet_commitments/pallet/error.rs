//! The type `Commitments` pallet error.

use crate::fixed::{self, DecodeError};

/// An error of the `Commitments` pallet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Kind {
    /// The upstream `TooManyFieldsInCommitmentInfo` variant.
    TooManyFieldsInCommitmentInfo = 0,
    /// The upstream `AccountNotAllowedCommit` variant.
    AccountNotAllowedCommit = 1,
    /// The upstream `SpaceLimitExceeded` variant.
    SpaceLimitExceeded = 2,
    /// The upstream `UnexpectedUnreserveLeftover` variant.
    UnexpectedUnreserveLeftover = 3,
    /// The upstream `TimelockRevealFailedNotAllowed` variant.
    TimelockRevealFailedNotAllowed = 4,
    /// The upstream `MechanismDoesNotExist` variant.
    MechanismDoesNotExist = 5,
    /// The upstream `AccountNotAuthorized` variant.
    AccountNotAuthorized = 6,
    /// The upstream `BurnPriceLimitExceeded` variant.
    BurnPriceLimitExceeded = 7,
    /// The upstream `FreeCommitmentDisabled` variant.
    FreeCommitmentDisabled = 8,
    /// The upstream `ChannelMigrationPending` variant.
    ChannelMigrationPending = 9,
}

const _: () = assert!(size_of::<Kind>() == 1 && align_of::<Kind>() == 1, "one SCALE tag byte");

impl Kind {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::TooManyFieldsInCommitmentInfo,
            1 => Self::AccountNotAllowedCommit,
            2 => Self::SpaceLimitExceeded,
            3 => Self::UnexpectedUnreserveLeftover,
            4 => Self::TimelockRevealFailedNotAllowed,
            5 => Self::MechanismDoesNotExist,
            6 => Self::AccountNotAuthorized,
            7 => Self::BurnPriceLimitExceeded,
            8 => Self::FreeCommitmentDisabled,
            9 => Self::ChannelMigrationPending,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}
