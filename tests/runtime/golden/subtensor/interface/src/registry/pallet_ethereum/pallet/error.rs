//! The type `Ethereum` pallet error.

use crate::fixed::{self, DecodeError};

/// An error of the `Ethereum` pallet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Kind {
    /// The upstream `InvalidSignature` variant.
    InvalidSignature = 0,
    /// The upstream `PreLogExists` variant.
    PreLogExists = 1,
}

const _: () = assert!(size_of::<Kind>() == 1 && align_of::<Kind>() == 1, "one SCALE tag byte");

impl Kind {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::InvalidSignature,
            1 => Self::PreLogExists,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}
