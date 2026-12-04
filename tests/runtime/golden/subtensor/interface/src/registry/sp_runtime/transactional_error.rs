//! The type `System.Events`.

use crate::fixed::{self, DecodeError};

/// The SCALE variants of `System.Events`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum TransactionalError {
    /// The upstream `LimitReached` variant.
    LimitReached = 0,
    /// The upstream `NoLayer` variant.
    NoLayer = 1,
}

const _: () = assert!(
    size_of::<TransactionalError>() == 1 && align_of::<TransactionalError>() == 1,
    "one SCALE tag byte"
);

impl TransactionalError {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::LimitReached,
            1 => Self::NoLayer,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}
