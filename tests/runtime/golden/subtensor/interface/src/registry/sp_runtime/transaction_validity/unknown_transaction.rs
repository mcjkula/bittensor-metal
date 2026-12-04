//! The type `sp_runtime.transaction_validity.UnknownTransaction`.

use crate::fixed::{self, DecodeError};

/// The SCALE variants of `sp_runtime.transaction_validity.UnknownTransaction`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnknownTransaction {
    /// The upstream `CannotLookup` variant.
    CannotLookup,
    /// The upstream `NoUnsignedValidator` variant.
    NoUnsignedValidator,
    /// The upstream `Custom` variant.
    Code {
        /// The `value` field of this event.
        value: u8,
    },
}

/// Reads the tagged value at the front of the encoding.
pub(crate) fn read(input: &[u8]) -> Result<(UnknownTransaction, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => Ok((UnknownTransaction::CannotLookup, rest)),
        1 => Ok((UnknownTransaction::NoUnsignedValidator, rest)),
        2 => {
            let (value, rest) = fixed::scalar::<u8>(rest)?;
            Ok((UnknownTransaction::Code { value }, rest))
        }
        _ => Err(DecodeError::InvalidTag),
    }
}
