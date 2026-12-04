//! The type `Grandpa` pallet error.

use crate::fixed::{self, DecodeError};

/// An error of the `Grandpa` pallet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Kind {
    /// The upstream `PauseFailed` variant.
    InvalidPause = 0,
    /// The upstream `ResumeFailed` variant.
    InvalidResume = 1,
    /// The upstream `ChangePending` variant.
    ChangePending = 2,
    /// The upstream `TooSoon` variant.
    TooSoon = 3,
    /// The upstream `InvalidKeyOwnershipProof` variant.
    InvalidKeyOwnershipProof = 4,
    /// The upstream `InvalidEquivocationProof` variant.
    InvalidEquivocationProof = 5,
    /// The upstream `DuplicateOffenceReport` variant.
    DuplicateOffenceReport = 6,
}

const _: () = assert!(size_of::<Kind>() == 1 && align_of::<Kind>() == 1, "one SCALE tag byte");

impl Kind {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::InvalidPause,
            1 => Self::InvalidResume,
            2 => Self::ChangePending,
            3 => Self::TooSoon,
            4 => Self::InvalidKeyOwnershipProof,
            5 => Self::InvalidEquivocationProof,
            6 => Self::DuplicateOffenceReport,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}
