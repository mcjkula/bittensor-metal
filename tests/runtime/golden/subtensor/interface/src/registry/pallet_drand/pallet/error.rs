//! The type `Drand` pallet error.

use crate::fixed::{self, DecodeError};

/// An error of the `Drand` pallet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Kind {
    /// The upstream `NoneValue` variant.
    NoneValue = 0,
    /// The upstream `StorageOverflow` variant.
    StorageOverflow = 1,
    /// The upstream `DrandConnectionFailure` variant.
    InvalidDrandConnection = 2,
    /// The upstream `UnverifiedPulse` variant.
    UnverifiedPulse = 3,
    /// The upstream `InvalidRoundNumber` variant.
    InvalidRoundNumber = 4,
    /// The upstream `PulseVerificationError` variant.
    InvalidPulseVerification = 5,
}

const _: () = assert!(size_of::<Kind>() == 1 && align_of::<Kind>() == 1, "one SCALE tag byte");

impl Kind {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::NoneValue,
            1 => Self::StorageOverflow,
            2 => Self::InvalidDrandConnection,
            3 => Self::UnverifiedPulse,
            4 => Self::InvalidRoundNumber,
            5 => Self::InvalidPulseVerification,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}
