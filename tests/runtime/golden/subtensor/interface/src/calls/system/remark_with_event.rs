//! The call `System::remark_with_event`.

use crate::input::{self, Encode, EncodeError, Lend};

/// The index of the pallet `System` in the runtime.
pub const PALLET_INDEX: u8 = 0;

/// The index of the call `System::remark_with_event` in its pallet.
pub const CALL_INDEX: u8 = 7;

/// The input of the arguments of the call `System::remark_with_event`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments<'input> {
    /// The field `remark`, of type `Vec<u8>`.
    pub remark: &'input [u8],
}

impl Encode for Arguments<'_> {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, input::elements_len(self.remark.len(), 1)?)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = input::write_prefix(self.remark.len(), rest)?;
        rest = input::write_bytes(self.remark, rest)?;
        Ok(rest)
    }
}
