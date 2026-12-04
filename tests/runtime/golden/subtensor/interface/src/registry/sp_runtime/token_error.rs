//! The type `System.Events`.

use crate::fixed::{self, DecodeError};

/// The SCALE variants of `System.Events`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum TokenError {
    /// The upstream `BelowMinimum` variant.
    BelowMinimum = 2,
    /// The upstream `Blocked` variant.
    Blocked = 9,
    /// The upstream `CannotCreate` variant.
    CannotCreate = 3,
    /// The upstream `CannotCreateHold` variant.
    CannotCreateHold = 7,
    /// The upstream `Frozen` variant.
    Frozen = 5,
    /// The upstream `FundsUnavailable` variant.
    FundsUnavailable = 0,
    /// The upstream `NotExpendable` variant.
    NotExpendable = 8,
    /// The upstream `OnlyProvider` variant.
    OnlyProvider = 1,
    /// The upstream `UnknownAsset` variant.
    UnknownAsset = 4,
    /// The upstream `Unsupported` variant.
    Unsupported = 6,
}

const _: () =
    assert!(size_of::<TokenError>() == 1 && align_of::<TokenError>() == 1, "one SCALE tag byte");

impl TokenError {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::FundsUnavailable,
            1 => Self::OnlyProvider,
            2 => Self::BelowMinimum,
            3 => Self::CannotCreate,
            4 => Self::UnknownAsset,
            5 => Self::Frozen,
            6 => Self::Unsupported,
            7 => Self::CannotCreateHold,
            8 => Self::NotExpendable,
            9 => Self::Blocked,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}
