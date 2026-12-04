//! The call `Contracts::set_code`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::primitive_types::h256;
use crate::registry::sp_runtime::multiaddress::multi_address::MultiAddress;

/// The index of the pallet `Contracts` in the runtime.
pub const PALLET_INDEX: u8 = 29;

/// The index of the call `Contracts::set_code` in its pallet.
pub const CALL_INDEX: u8 = 5;

/// The input of the arguments of the call `Contracts::set_code`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments<'input> {
    /// The field `dest`, of type `sp_runtime::multiaddress::MultiAddress`.
    pub destination: MultiAddress<'input>,
    /// The field `code_hash`, of type `primitive_types::H256`.
    pub code_hash: h256::H256,
}

impl Encode for Arguments<'_> {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, self.destination.encoded_len(lent)?)?;
        size = input::add(size, h256::H256::ENCODED_BYTES)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = self.destination.write(rest)?;
        rest = self.code_hash.encode_into(rest).map_err(input::short)?;
        Ok(rest)
    }
}
