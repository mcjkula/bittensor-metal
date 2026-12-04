//! The type `Result`.

use crate::fixed::{self, DecodeError};
use crate::registry::sp_runtime::transaction_validity::transaction_validity_error::{
    self, TransactionValidityError,
};
use crate::registry::sp_runtime::transaction_validity::valid_transaction::ValidTransaction;

/// The SCALE variants of `Result`.
#[expect(
    clippy::large_enum_variant,
    reason = "crate::registry::variants::tagged_transaction_queue_validate_transaction::read returns the decoded variant without allocation"
)]
#[derive(Debug, Clone, Copy)]
pub enum ResultKind<'input> {
    /// The upstream `Ok` variant.
    Ok {
        /// The `value` field of this event.
        value: ValidTransaction<'input>,
    },
    /// The upstream `Err` variant.
    Err {
        /// The `value` field of this event.
        value: TransactionValidityError,
    },
}

/// Reads the tagged value at the front of the encoding.
pub(crate) fn read(input: &[u8]) -> Result<(ResultKind<'_>, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => {
            let (value, rest) = ValidTransaction::read(rest)?;
            Ok((ResultKind::Ok { value }, rest))
        }
        1 => {
            let (value, rest) = transaction_validity_error::read(rest)?;
            Ok((ResultKind::Err { value }, rest))
        }
        _ => Err(DecodeError::InvalidTag),
    }
}
