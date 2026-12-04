//! The call `Balances::transfer_allow_death`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::sp_runtime::multiaddress::multi_address::MultiAddress;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The index of the pallet `Balances` in the runtime.
pub const PALLET_INDEX: u8 = 5;

/// The index of the call `Balances::transfer_allow_death` in its pallet.
pub const CALL_INDEX: u8 = 0;

/// The input of the arguments of the call `Balances::transfer_allow_death`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments<'input> {
    /// The field `dest`, of type `sp_runtime::multiaddress::MultiAddress`.
    pub destination: MultiAddress<'input>,
    /// The field `value`, of type `Compact<subtensor_runtime_common::currency::TaoBalance>`.
    pub value: TaoBalance,
}

impl Encode for Arguments<'_> {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, self.destination.encoded_len(lent)?)?;
        size = input::add(size, input::compact_len(u128::from(self.value.value)))?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = self.destination.write(rest)?;
        rest = input::write_compact(u128::from(self.value.value), rest)?;
        Ok(rest)
    }
}
