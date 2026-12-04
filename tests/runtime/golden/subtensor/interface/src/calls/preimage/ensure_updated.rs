//! The call `Preimage::ensure_updated`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::primitive_types::h256;

/// The index of the pallet `Preimage` in the runtime.
pub const PALLET_INDEX: u8 = 14;

/// The index of the call `Preimage::ensure_updated` in its pallet.
pub const CALL_INDEX: u8 = 4;

/// The input of the arguments of the call `Preimage::ensure_updated`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments<'input> {
    /// The field `hashes`, of type `Vec<primitive_types::H256>`.
    pub hashes: &'input [h256::H256],
}

impl Encode for Arguments<'_> {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size =
            input::add(size, input::elements_len(self.hashes.len(), h256::H256::ENCODED_BYTES)?)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = input::write_prefix(self.hashes.len(), rest)?;
        for value0 in self.hashes {
            rest = value0.encode_into(rest).map_err(input::short)?;
        }
        Ok(rest)
    }
}
