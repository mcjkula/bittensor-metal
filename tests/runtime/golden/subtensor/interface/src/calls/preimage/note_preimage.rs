//! The call `Preimage::note_preimage`.

use crate::input::{self, Encode, EncodeError, Lend};

/// The index of the pallet `Preimage` in the runtime.
pub const PALLET_INDEX: u8 = 14;

/// The index of the call `Preimage::note_preimage` in its pallet.
pub const CALL_INDEX: u8 = 0;

/// The input of the arguments of the call `Preimage::note_preimage`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments<'input> {
    /// The field `bytes`, of type `Vec<u8>`.
    pub bytes: &'input [u8],
}

impl Encode for Arguments<'_> {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, input::elements_len(self.bytes.len(), 1)?)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = input::write_prefix(self.bytes.len(), rest)?;
        rest = input::write_bytes(self.bytes, rest)?;
        Ok(rest)
    }
}
