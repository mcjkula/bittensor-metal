//! The type `System.Events`.

use crate::fixed::{self, DecodeError};

/// The SCALE variants of `System.Events`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum OrderSide {
    /// The upstream `Buy` variant.
    Buy = 0,
    /// The upstream `Sell` variant.
    Sell = 1,
}

const _: () =
    assert!(size_of::<OrderSide>() == 1 && align_of::<OrderSide>() == 1, "one SCALE tag byte");

impl OrderSide {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::Buy,
            1 => Self::Sell,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}
