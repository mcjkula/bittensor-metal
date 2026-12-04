//! The type `Balances.Holds`.

use crate::fixed::{self, DecodeError};

/// The SCALE variants of `Balances.Holds`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum HoldReason {
    /// The upstream `EnterOrExtend` variant.
    EnterOrExtend = 0,
}

const _: () =
    assert!(size_of::<HoldReason>() == 1 && align_of::<HoldReason>() == 1, "one SCALE tag byte");

impl HoldReason {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::EnterOrExtend,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}
