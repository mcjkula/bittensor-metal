//! The type `evm_core.error.ExitFatal`.

use crate::fixed::{self, DecodeError};
use crate::registry::evm_core::error::exit_error::{self, ExitError};

/// The SCALE variants of `evm_core.error.ExitFatal`.
#[derive(Debug, Clone, Copy)]
pub enum ExitFatal<'input> {
    /// The upstream `NotSupported` variant.
    NotSupported,
    /// The upstream `UnhandledInterrupt` variant.
    UnhandledInterrupt,
    /// The upstream `CallErrorAsFatal` variant.
    CallErrorAsFatal {
        /// The `value` field of this event.
        value: ExitError<'input>,
    },
    /// The upstream `Other` variant.
    Message {
        /// The `value` field of this event.
        value: &'input str,
    },
}

/// Reads the tagged value at the front of the encoding.
pub(crate) fn read(input: &[u8]) -> Result<(ExitFatal<'_>, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => Ok((ExitFatal::NotSupported, rest)),
        1 => Ok((ExitFatal::UnhandledInterrupt, rest)),
        2 => {
            let (value, rest) = exit_error::read(rest)?;
            Ok((ExitFatal::CallErrorAsFatal { value }, rest))
        }
        3 => {
            let (value, rest) = fixed::text(rest)?;
            Ok((ExitFatal::Message { value }, rest))
        }
        _ => Err(DecodeError::InvalidTag),
    }
}
