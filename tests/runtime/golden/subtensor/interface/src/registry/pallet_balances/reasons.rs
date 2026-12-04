//! The type `Balances.Locks`.

use crate::fixed::{self, DecodeError};

/// The SCALE variants of `Balances.Locks`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Reasons {
    /// The upstream `Fee` variant.
    Fee = 0,
    /// The upstream `Misc` variant.
    NonFee = 1,
    /// The upstream `All` variant.
    All = 2,
}

const _: () =
    assert!(size_of::<Reasons>() == 1 && align_of::<Reasons>() == 1, "one SCALE tag byte");

impl Reasons {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::Fee,
            1 => Self::NonFee,
            2 => Self::All,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}
