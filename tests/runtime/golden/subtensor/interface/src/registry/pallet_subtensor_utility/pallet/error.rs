//! The type `Utility` pallet error.

use crate::fixed::{self, DecodeError};

/// An error of the `Utility` pallet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Kind {
    /// The upstream `TooManyCalls` variant.
    TooManyCalls = 0,
    /// The upstream `InvalidDerivedAccount` variant.
    InvalidDerivedAccount = 1,
    /// The upstream `SafeDerivationFailed` variant.
    InvalidSafeDerivation = 2,
}

const _: () = assert!(size_of::<Kind>() == 1 && align_of::<Kind>() == 1, "one SCALE tag byte");

impl Kind {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::TooManyCalls,
            1 => Self::InvalidDerivedAccount,
            2 => Self::InvalidSafeDerivation,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}
