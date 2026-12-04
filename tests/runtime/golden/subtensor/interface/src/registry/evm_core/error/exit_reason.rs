//! The type `evm_core.error.ExitReason`.

use crate::fixed::{self, DecodeError};
use crate::registry::evm_core::error::exit_error::{self, ExitError};
use crate::registry::evm_core::error::exit_fatal::{self, ExitFatal};
use crate::registry::evm_core::error::exit_revert::ExitRevert;
use crate::registry::evm_core::error::exit_succeed::ExitSucceed;

/// The SCALE variants of `evm_core.error.ExitReason`.
#[derive(Debug, Clone, Copy)]
pub enum ExitReason<'input> {
    /// The upstream `Succeed` variant.
    Succeed {
        /// The `value` field of this event.
        value: ExitSucceed,
    },
    /// The upstream `Error` variant.
    Error {
        /// The `value` field of this event.
        value: ExitError<'input>,
    },
    /// The upstream `Revert` variant.
    Revert {
        /// The `value` field of this event.
        value: ExitRevert,
    },
    /// The upstream `Fatal` variant.
    Fatal {
        /// The `value` field of this event.
        value: ExitFatal<'input>,
    },
}

/// Reads the tagged value at the front of the encoding.
pub(crate) fn read(input: &[u8]) -> Result<(ExitReason<'_>, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => {
            let (value, rest) = ExitSucceed::read(rest)?;
            Ok((ExitReason::Succeed { value }, rest))
        }
        1 => {
            let (value, rest) = exit_error::read(rest)?;
            Ok((ExitReason::Error { value }, rest))
        }
        2 => {
            let (value, rest) = ExitRevert::read(rest)?;
            Ok((ExitReason::Revert { value }, rest))
        }
        3 => {
            let (value, rest) = exit_fatal::read(rest)?;
            Ok((ExitReason::Fatal { value }, rest))
        }
        _ => Err(DecodeError::InvalidTag),
    }
}
