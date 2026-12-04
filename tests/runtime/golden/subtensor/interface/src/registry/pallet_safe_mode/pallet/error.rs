//! The type `SafeMode` pallet error.

use crate::fixed::{self, DecodeError};

/// An error of the `SafeMode` pallet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Kind {
    /// The upstream `Entered` variant.
    Entered = 0,
    /// The upstream `Exited` variant.
    Exited = 1,
    /// The upstream `NotConfigured` variant.
    NotConfigured = 2,
    /// The upstream `NoDeposit` variant.
    NoDeposit = 3,
    /// The upstream `AlreadyDeposited` variant.
    AlreadyDeposited = 4,
    /// The upstream `CannotReleaseYet` variant.
    CannotReleaseYet = 5,
    /// The upstream `CurrencyError` variant.
    InvalidCurrency = 6,
}

const _: () = assert!(size_of::<Kind>() == 1 && align_of::<Kind>() == 1, "one SCALE tag byte");

impl Kind {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::Entered,
            1 => Self::Exited,
            2 => Self::NotConfigured,
            3 => Self::NoDeposit,
            4 => Self::AlreadyDeposited,
            5 => Self::CannotReleaseYet,
            6 => Self::InvalidCurrency,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}
