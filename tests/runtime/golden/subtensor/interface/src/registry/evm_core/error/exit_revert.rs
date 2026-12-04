//! The type `System.Events`.

use crate::fixed::{self, DecodeError};

/// The SCALE variants of `System.Events`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ExitRevert {
    /// The upstream `Reverted` variant.
    Reverted = 0,
}

const _: () =
    assert!(size_of::<ExitRevert>() == 1 && align_of::<ExitRevert>() == 1, "one SCALE tag byte");

impl ExitRevert {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::Reverted,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}
