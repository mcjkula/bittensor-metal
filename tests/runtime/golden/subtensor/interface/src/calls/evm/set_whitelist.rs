//! The call `EVM::set_whitelist`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::primitive_types::h160;

/// The index of the pallet `EVM` in the runtime.
pub const PALLET_INDEX: u8 = 22;

/// The index of the call `EVM::set_whitelist` in its pallet.
pub const CALL_INDEX: u8 = 4;

/// The input of the arguments of the call `EVM::set_whitelist`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments<'input> {
    /// The field `new`, of type `Vec<primitive_types::H160>`.
    pub new: &'input [h160::H160],
}

impl Encode for Arguments<'_> {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, input::elements_len(self.new.len(), h160::H160::ENCODED_BYTES)?)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = input::write_prefix(self.new.len(), rest)?;
        for value0 in self.new {
            rest = value0.encode_into(rest).map_err(input::short)?;
        }
        Ok(rest)
    }
}
