//! The type `System.Events`.

use crate::fixed::{self, DecodeError};

/// The SCALE variants of `System.Events`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ExitReason {
    /// The upstream `Timeout` variant.
    Timeout = 0,
    /// The upstream `Force` variant.
    Force = 1,
}

const _: () =
    assert!(size_of::<ExitReason>() == 1 && align_of::<ExitReason>() == 1, "one SCALE tag byte");

impl ExitReason {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::Timeout,
            1 => Self::Force,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}
