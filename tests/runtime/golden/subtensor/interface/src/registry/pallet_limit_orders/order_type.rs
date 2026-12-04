//! The type `System.Events`.

use crate::fixed::{self, DecodeError};

/// The SCALE variants of `System.Events`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum OrderType {
    /// The upstream `LimitBuy` variant.
    LimitBuy = 0,
    /// The upstream `TakeProfit` variant.
    TakeProfit = 1,
    /// The upstream `StopLoss` variant.
    StopLoss = 2,
}

const _: () =
    assert!(size_of::<OrderType>() == 1 && align_of::<OrderType>() == 1, "one SCALE tag byte");

impl OrderType {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::LimitBuy,
            1 => Self::TakeProfit,
            2 => Self::StopLoss,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}
