//! The call `Balances::force_set_balance`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::sp_runtime::multiaddress::multi_address::MultiAddress;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The index of the pallet `Balances` in the runtime.
pub const PALLET_INDEX: u8 = 5;

/// The index of the call `Balances::force_set_balance` in its pallet.
pub const CALL_INDEX: u8 = 8;

/// The input of the arguments of the call `Balances::force_set_balance`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments<'input> {
    /// The field `who`, of type `sp_runtime::multiaddress::MultiAddress`.
    pub who: MultiAddress<'input>,
    /// The field `new_free`, of type `Compact<subtensor_runtime_common::currency::TaoBalance>`.
    pub new_free: TaoBalance,
}

impl Encode for Arguments<'_> {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, self.who.encoded_len(lent)?)?;
        size = input::add(size, input::compact_len(u128::from(self.new_free.value)))?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = self.who.write(rest)?;
        rest = input::write_compact(u128::from(self.new_free.value), rest)?;
        Ok(rest)
    }
}
