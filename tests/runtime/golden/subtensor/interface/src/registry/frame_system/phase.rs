//! The type The SCALE variants of `Phase`..

use crate::fixed::{self, DecodeError};

/// The SCALE variants of `Phase`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// The upstream `ApplyExtrinsic` variant.
    ApplyExtrinsic {
        /// The upstream `value` field.
        value: u32,
    },
    /// The upstream `Finalization` variant.
    Finalization,
    /// The upstream `Initialization` variant.
    Initialization,
}

impl Phase {
    /// Reads the SCALE tag and its payload.
    pub fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        match tag {
            0 => {
                let (value, rest) = fixed::scalar::<u32>(rest)?;
                Ok((Self::ApplyExtrinsic { value }, rest))
            }
            1 => Ok((Self::Finalization, rest)),
            2 => Ok((Self::Initialization, rest)),
            _ => Err(DecodeError::InvalidTag),
        }
    }
}
