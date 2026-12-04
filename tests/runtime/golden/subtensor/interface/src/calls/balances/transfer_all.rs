//! The call `Balances::transfer_all`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::sp_runtime::multiaddress::multi_address::MultiAddress;

/// The index of the pallet `Balances` in the runtime.
pub const PALLET_INDEX: u8 = 5;

/// The index of the call `Balances::transfer_all` in its pallet.
pub const CALL_INDEX: u8 = 4;

/// The input of the arguments of the call `Balances::transfer_all`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments<'input> {
    /// The field `dest`, of type `sp_runtime::multiaddress::MultiAddress`.
    pub destination: MultiAddress<'input>,
    /// The field `keep_alive`, of type `bool`.
    pub keep_alive: u8,
}

impl Encode for Arguments<'_> {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, self.destination.encoded_len(lent)?)?;
        let _: bool = input::check_bool(self.keep_alive)?;
        size = input::add(size, 1)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = self.destination.write(rest)?;
        rest = input::write_scalar(self.keep_alive, rest)?;
        Ok(rest)
    }
}
