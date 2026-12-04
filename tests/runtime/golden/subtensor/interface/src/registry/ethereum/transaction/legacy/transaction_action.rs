//! The type `ethereum.transaction.legacy.TransactionAction`.

use crate::fixed::{self, DecodeError};
use crate::registry::primitive_types::h160;

/// The SCALE variants of `ethereum.transaction.legacy.TransactionAction`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransactionAction {
    /// The upstream `Call` variant.
    Call {
        /// The `value` field of this event.
        value: h160::H160,
    },
    /// The upstream `Create` variant.
    Create,
}

/// Reads the tagged value at the front of the encoding.
pub(crate) fn read(input: &[u8]) -> Result<(TransactionAction, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => {
            let (value, rest) = h160::H160::decode(rest)?;
            Ok((TransactionAction::Call { value }, rest))
        }
        1 => Ok((TransactionAction::Create, rest)),
        _ => Err(DecodeError::InvalidTag),
    }
}
