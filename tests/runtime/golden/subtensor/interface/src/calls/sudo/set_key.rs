//! The call `Sudo::set_key`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::sp_runtime::multiaddress::multi_address::MultiAddress;

/// The index of the pallet `Sudo` in the runtime.
pub const PALLET_INDEX: u8 = 12;

/// The index of the call `Sudo::set_key` in its pallet.
pub const CALL_INDEX: u8 = 2;

/// The input of the arguments of the call `Sudo::set_key`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments<'input> {
    /// The field `new`, of type `sp_runtime::multiaddress::MultiAddress`.
    pub new: MultiAddress<'input>,
}

impl Encode for Arguments<'_> {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, self.new.encoded_len(lent)?)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = self.new.write(rest)?;
        Ok(rest)
    }
}
