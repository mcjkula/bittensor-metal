//! The type `sp_runtime.transaction_validity.TransactionValidityError`.

use crate::fixed::{self, DecodeError};
use crate::registry::sp_runtime::transaction_validity::invalid_transaction::{
    self, InvalidTransaction,
};
use crate::registry::sp_runtime::transaction_validity::unknown_transaction::{
    self, UnknownTransaction,
};

/// The SCALE variants of `sp_runtime.transaction_validity.TransactionValidityError`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransactionValidityError {
    /// The upstream `Invalid` variant.
    Invalid {
        /// The `value` field of this event.
        value: InvalidTransaction,
    },
    /// The upstream `Unknown` variant.
    UnknownTransaction {
        /// The `value` field of this event.
        value: UnknownTransaction,
    },
}

/// Reads the tagged value at the front of the encoding.
pub(crate) fn read(input: &[u8]) -> Result<(TransactionValidityError, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => {
            let (value, rest) = invalid_transaction::read(rest)?;
            Ok((TransactionValidityError::Invalid { value }, rest))
        }
        1 => {
            let (value, rest) = unknown_transaction::read(rest)?;
            Ok((TransactionValidityError::UnknownTransaction { value }, rest))
        }
        _ => Err(DecodeError::InvalidTag),
    }
}
