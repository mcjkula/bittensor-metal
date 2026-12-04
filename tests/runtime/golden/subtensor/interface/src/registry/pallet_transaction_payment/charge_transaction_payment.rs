//! The type `pallet_transaction_payment.ChargeTransactionPayment`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The input of `pallet_transaction_payment.ChargeTransactionPayment`.
#[derive(Debug, Clone, Copy)]
pub struct ChargeTransactionPayment {
    /// The field `value`, of type `Compact<subtensor_runtime_common::currency::TaoBalance>`.
    pub value: TaoBalance,
}

impl Encode for ChargeTransactionPayment {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 0;
        size = input::add(size, input::compact_len(u128::from(self.value.value)))?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = output;
        rest = input::write_compact(u128::from(self.value.value), rest)?;
        Ok(rest)
    }
}
