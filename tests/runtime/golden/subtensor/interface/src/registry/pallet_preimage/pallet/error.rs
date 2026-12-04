//! The type `Preimage` pallet error.

use crate::fixed::{self, DecodeError};

/// An error of the `Preimage` pallet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Kind {
    /// The upstream `TooBig` variant.
    TooBig = 0,
    /// The upstream `AlreadyNoted` variant.
    AlreadyNoted = 1,
    /// The upstream `NotAuthorized` variant.
    NotAuthorized = 2,
    /// The upstream `NotNoted` variant.
    NotNoted = 3,
    /// The upstream `Requested` variant.
    Requested = 4,
    /// The upstream `NotRequested` variant.
    NotRequested = 5,
    /// The upstream `TooMany` variant.
    TooMany = 6,
    /// The upstream `TooFew` variant.
    TooFew = 7,
}

const _: () = assert!(size_of::<Kind>() == 1 && align_of::<Kind>() == 1, "one SCALE tag byte");

impl Kind {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::TooBig,
            1 => Self::AlreadyNoted,
            2 => Self::NotAuthorized,
            3 => Self::NotNoted,
            4 => Self::Requested,
            5 => Self::NotRequested,
            6 => Self::TooMany,
            7 => Self::TooFew,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}
