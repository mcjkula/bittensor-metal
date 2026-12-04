//! The type `ethereum.receipt.ReceiptV4`.

use crate::fixed::{self, DecodeError};
use crate::registry::ethereum::receipt::eip658_receipt::Eip658Receipt;

/// The SCALE variants of `ethereum.receipt.ReceiptV4`.
#[derive(Debug, Clone, Copy)]
pub enum ReceiptV4<'input> {
    /// The upstream `Legacy` variant.
    Legacy {
        /// The `value` field of this event.
        value: Eip658Receipt<'input>,
    },
    /// The upstream `EIP2930` variant.
    Eip2930 {
        /// The `value` field of this event.
        value: Eip658Receipt<'input>,
    },
    /// The upstream `EIP1559` variant.
    Eip1559 {
        /// The `value` field of this event.
        value: Eip658Receipt<'input>,
    },
    /// The upstream `EIP7702` variant.
    Eip7702 {
        /// The `value` field of this event.
        value: Eip658Receipt<'input>,
    },
}

/// Reads the tagged value at the front of the encoding.
pub fn read(input: &[u8]) -> Result<(ReceiptV4<'_>, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => {
            let (value, rest) = Eip658Receipt::read(rest)?;
            Ok((ReceiptV4::Legacy { value }, rest))
        }
        1 => {
            let (value, rest) = Eip658Receipt::read(rest)?;
            Ok((ReceiptV4::Eip2930 { value }, rest))
        }
        2 => {
            let (value, rest) = Eip658Receipt::read(rest)?;
            Ok((ReceiptV4::Eip1559 { value }, rest))
        }
        3 => {
            let (value, rest) = Eip658Receipt::read(rest)?;
            Ok((ReceiptV4::Eip7702 { value }, rest))
        }
        _ => Err(DecodeError::InvalidTag),
    }
}
