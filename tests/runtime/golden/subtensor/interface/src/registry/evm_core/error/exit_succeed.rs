//! The type `System.Events`.

use crate::fixed::{self, DecodeError};

/// The SCALE variants of `System.Events`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ExitSucceed {
    /// The upstream `Stopped` variant.
    Stopped = 0,
    /// The upstream `Returned` variant.
    Returned = 1,
    /// The upstream `Suicided` variant.
    Suicided = 2,
}

const _: () =
    assert!(size_of::<ExitSucceed>() == 1 && align_of::<ExitSucceed>() == 1, "one SCALE tag byte");

impl ExitSucceed {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::Stopped,
            1 => Self::Returned,
            2 => Self::Suicided,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}
