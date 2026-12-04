//! The type `System.Events`.

use crate::fixed::{self, DecodeError};

/// The SCALE variants of `System.Events`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum BalanceStatus {
    /// The upstream `Free` variant.
    Free = 0,
    /// The upstream `Reserved` variant.
    Reserved = 1,
}

const _: () = assert!(
    size_of::<BalanceStatus>() == 1 && align_of::<BalanceStatus>() == 1,
    "one SCALE tag byte"
);

impl BalanceStatus {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::Free,
            1 => Self::Reserved,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}
