//! The call `System::kill_prefix`.

use crate::input::{self, Encode, EncodeError, Lend};

/// The index of the pallet `System` in the runtime.
pub const PALLET_INDEX: u8 = 0;

/// The index of the call `System::kill_prefix` in its pallet.
pub const CALL_INDEX: u8 = 6;

/// The input of the arguments of the call `System::kill_prefix`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments<'input> {
    /// The field `prefix`, of type `Vec<u8>`.
    pub prefix: &'input [u8],
    /// The field `subkeys`, of type `u32`.
    pub subkeys: u32,
}

impl Encode for Arguments<'_> {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, input::elements_len(self.prefix.len(), 1)?)?;
        size = input::add(size, 4)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = input::write_prefix(self.prefix.len(), rest)?;
        rest = input::write_bytes(self.prefix, rest)?;
        rest = input::write_scalar(self.subkeys, rest)?;
        Ok(rest)
    }
}
