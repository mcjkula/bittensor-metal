//! The type `pallet_limit_orders.OrderStatus`.

use crate::fixed::{self, DecodeError};

/// The SCALE variants of `pallet_limit_orders.OrderStatus`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderStatus {
    /// The upstream `Fulfilled` variant.
    Fulfilled,
    /// The upstream `PartiallyFilled` variant.
    PartiallyFilled {
        /// The `value` field of this event.
        value: u64,
    },
    /// The upstream `Cancelled` variant.
    Cancelled,
}

/// Reads the tagged value at the front of the encoding.
pub(crate) fn read(input: &[u8]) -> Result<(OrderStatus, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => Ok((OrderStatus::Fulfilled, rest)),
        1 => {
            let (value, rest) = fixed::scalar::<u64>(rest)?;
            Ok((OrderStatus::PartiallyFilled { value }, rest))
        }
        2 => Ok((OrderStatus::Cancelled, rest)),
        _ => Err(DecodeError::InvalidTag),
    }
}

impl OrderStatus {
    /// Reads the SCALE tag and its payload.
    pub fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        match tag {
            0 => Ok((Self::Fulfilled, rest)),
            1 => {
                let (value, rest) = fixed::scalar::<u64>(rest)?;
                Ok((Self::PartiallyFilled { value }, rest))
            }
            2 => Ok((Self::Cancelled, rest)),
            _ => Err(DecodeError::InvalidTag),
        }
    }
}
