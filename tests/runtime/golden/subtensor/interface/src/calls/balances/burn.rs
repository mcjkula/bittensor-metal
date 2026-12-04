//! The call `Balances::burn`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The index of the pallet `Balances` in the runtime.
pub const PALLET_INDEX: u8 = 5;

/// The index of the call `Balances::burn` in its pallet.
pub const CALL_INDEX: u8 = 10;

/// The input of the arguments of the call `Balances::burn`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments {
    /// The field `value`, of type `Compact<subtensor_runtime_common::currency::TaoBalance>`.
    pub value: TaoBalance,
    /// The field `keep_alive`, of type `bool`.
    pub keep_alive: u8,
}

impl Encode for Arguments {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, input::compact_len(u128::from(self.value.value)))?;
        let _: bool = input::check_bool(self.keep_alive)?;
        size = input::add(size, 1)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = input::write_compact(u128::from(self.value.value), rest)?;
        rest = input::write_scalar(self.keep_alive, rest)?;
        Ok(rest)
    }
}
