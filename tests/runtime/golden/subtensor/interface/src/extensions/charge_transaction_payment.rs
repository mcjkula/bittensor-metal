//! The transaction extension `ChargeTransactionPayment`.

use crate::input::{Encode as _, EncodeError};
use crate::registry::pallet_transaction_payment::charge_transaction_payment::ChargeTransactionPayment;

/// The input of `ChargeTransactionPayment`.
#[derive(Debug, Clone, Copy)]
pub struct Input {
    /// The field `value`, of type `pallet_transaction_payment::ChargeTransactionPayment`.
    pub value: ChargeTransactionPayment,
}

impl Input {
    /// Writes the explicit SCALE encoding.
    pub fn encode_value(
        value: ChargeTransactionPayment,
        output: &mut [u8; 9],
    ) -> Result<usize, EncodeError> {
        let capacity = output.len();
        let mut rest = output.as_mut_slice();
        rest = value.write(rest)?;
        Ok(capacity.saturating_sub(rest.len()))
    }

    /// Writes the explicit and implicit encodings to scratch and returns their lengths.
    pub fn encode(
        self,
        value_output: &mut [u8; 9],
        implicit_output: &mut [u8; 0],
    ) -> Result<[usize; 2], EncodeError> {
        let value_len = Self::encode_value(self.value, value_output)?;
        let _: &mut [u8; 0] = implicit_output;
        let implicit_len = 0;
        Ok([value_len, implicit_len])
    }
}
