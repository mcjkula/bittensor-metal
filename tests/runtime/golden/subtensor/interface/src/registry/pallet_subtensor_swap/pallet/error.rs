//! The type `Swap` pallet error.

use crate::fixed::{self, DecodeError};

/// An error of the `Swap` pallet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Kind {
    /// The upstream `FeeRateTooHigh` variant.
    FeeRateTooHigh = 0,
    /// The upstream `InsufficientInputAmount` variant.
    InsufficientInputAmount = 1,
    /// The upstream `InsufficientLiquidity` variant.
    InsufficientLiquidity = 2,
    /// The upstream `PriceLimitExceeded` variant.
    PriceLimitExceeded = 3,
    /// The upstream `InsufficientBalance` variant.
    InsufficientBalance = 4,
    /// The upstream `InvalidTickRange` variant.
    InvalidTickRange = 5,
    /// The upstream `InvalidLiquidityValue` variant.
    InvalidLiquidityValue = 6,
    /// The upstream `ReservesTooLow` variant.
    ReservesTooLow = 7,
    /// The upstream `MechanismDoesNotExist` variant.
    MechanismDoesNotExist = 8,
    /// The upstream `SubtokenDisabled` variant.
    SubtokenDisabled = 9,
    /// The upstream `ReservesOutOfBalance` variant.
    ReservesOutOfBalance = 10,
    /// The upstream `SwapInputTooLarge` variant.
    SwapInputTooLarge = 11,
    /// The upstream `Deprecated` variant.
    Deprecated = 12,
}

const _: () = assert!(size_of::<Kind>() == 1 && align_of::<Kind>() == 1, "one SCALE tag byte");

impl Kind {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::FeeRateTooHigh,
            1 => Self::InsufficientInputAmount,
            2 => Self::InsufficientLiquidity,
            3 => Self::PriceLimitExceeded,
            4 => Self::InsufficientBalance,
            5 => Self::InvalidTickRange,
            6 => Self::InvalidLiquidityValue,
            7 => Self::ReservesTooLow,
            8 => Self::MechanismDoesNotExist,
            9 => Self::SubtokenDisabled,
            10 => Self::ReservesOutOfBalance,
            11 => Self::SwapInputTooLarge,
            12 => Self::Deprecated,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}
