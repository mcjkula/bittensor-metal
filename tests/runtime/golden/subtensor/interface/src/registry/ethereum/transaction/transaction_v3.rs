//! The type `ethereum.transaction.TransactionV3`.

use crate::fixed::{self, DecodeError};
use crate::registry::ethereum::transaction::eip1559::eip1559_transaction::Eip1559Transaction;
use crate::registry::ethereum::transaction::eip2930::eip2930_transaction::Eip2930Transaction;
use crate::registry::ethereum::transaction::eip7702::eip7702_transaction::Eip7702Transaction;
use crate::registry::ethereum::transaction::legacy::legacy_transaction::LegacyTransaction;

/// The SCALE variants of `ethereum.transaction.TransactionV3`.
#[derive(Debug, Clone, Copy)]
pub enum TransactionV3<'input> {
    /// The upstream `Legacy` variant.
    Legacy {
        /// The `value` field of this event.
        value: LegacyTransaction<'input>,
    },
    /// The upstream `EIP2930` variant.
    Eip2930 {
        /// The `value` field of this event.
        value: Eip2930Transaction<'input>,
    },
    /// The upstream `EIP1559` variant.
    Eip1559 {
        /// The `value` field of this event.
        value: Eip1559Transaction<'input>,
    },
    /// The upstream `EIP7702` variant.
    Eip7702 {
        /// The `value` field of this event.
        value: Eip7702Transaction<'input>,
    },
}

/// Reads the tagged value at the front of the encoding.
pub fn read(input: &[u8]) -> Result<(TransactionV3<'_>, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => {
            let (value, rest) = LegacyTransaction::read(rest)?;
            Ok((TransactionV3::Legacy { value }, rest))
        }
        1 => {
            let (value, rest) = Eip2930Transaction::read(rest)?;
            Ok((TransactionV3::Eip2930 { value }, rest))
        }
        2 => {
            let (value, rest) = Eip1559Transaction::read(rest)?;
            Ok((TransactionV3::Eip1559 { value }, rest))
        }
        3 => {
            let (value, rest) = Eip7702Transaction::read(rest)?;
            Ok((TransactionV3::Eip7702 { value }, rest))
        }
        _ => Err(DecodeError::InvalidTag),
    }
}
