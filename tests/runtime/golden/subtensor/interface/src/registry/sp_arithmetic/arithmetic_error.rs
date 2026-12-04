//! The type `System.Events`.

use crate::fixed::{self, DecodeError};

/// The SCALE variants of `System.Events`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ArithmeticError {
    /// The upstream `DivisionByZero` variant.
    DivisionByZero = 2,
    /// The upstream `Overflow` variant.
    Overflow = 1,
    /// The upstream `Underflow` variant.
    Underflow = 0,
}

const _: () = assert!(
    size_of::<ArithmeticError>() == 1 && align_of::<ArithmeticError>() == 1,
    "one SCALE tag byte"
);

impl ArithmeticError {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::Underflow,
            1 => Self::Overflow,
            2 => Self::DivisionByZero,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}
