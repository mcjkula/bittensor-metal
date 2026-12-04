//! The call `Proxy::set_real_pays_fee`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::sp_runtime::multiaddress::multi_address::MultiAddress;

/// The index of the pallet `Proxy` in the runtime.
pub const PALLET_INDEX: u8 = 16;

/// The index of the call `Proxy::set_real_pays_fee` in its pallet.
pub const CALL_INDEX: u8 = 11;

/// The input of the arguments of the call `Proxy::set_real_pays_fee`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments<'input> {
    /// The field `delegate`, of type `sp_runtime::multiaddress::MultiAddress`.
    pub delegate: MultiAddress<'input>,
    /// The field `pays_fee`, of type `bool`.
    pub pays_fee: u8,
}

impl Encode for Arguments<'_> {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, self.delegate.encoded_len(lent)?)?;
        let _: bool = input::check_bool(self.pays_fee)?;
        size = input::add(size, 1)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = self.delegate.write(rest)?;
        rest = input::write_scalar(self.pays_fee, rest)?;
        Ok(rest)
    }
}
