//! The type `System.Events`.

use crate::fixed::{self, DecodeError};
use crate::input::{self, Encode, EncodeError, Lend};

/// The SCALE variants of `System.Events`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum BasketTradePriceReference {
    /// The upstream `SpotOnly` variant.
    SpotOnly = 0,
    /// The upstream `StrictestEmaAndSpot` variant.
    StrictestEmaAndSpot = 1,
}

const _: () = assert!(
    size_of::<BasketTradePriceReference>() == 1 && align_of::<BasketTradePriceReference>() == 1,
    "one SCALE tag byte"
);

impl BasketTradePriceReference {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::SpotOnly,
            1 => Self::StrictestEmaAndSpot,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}
impl Encode for BasketTradePriceReference {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        Ok(1)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        match *self {
            Self::SpotOnly => input::write_bytes(&[0], output),
            Self::StrictestEmaAndSpot => input::write_bytes(&[1], output),
        }
    }
}
