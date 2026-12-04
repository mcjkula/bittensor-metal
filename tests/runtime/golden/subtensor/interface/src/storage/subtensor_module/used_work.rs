//! The storage entry `SubtensorModule::UsedWork`.

use crate::fixed::{self, DecodeError};
use crate::input::{self, Encode, EncodeError, Lend};

/// The input of the key of the storage entry `SubtensorModule::UsedWork`.
#[derive(Debug, Clone, Copy)]
pub struct Key<'input> {
    /// The field `field_0`, of type `Vec<u8>`.
    pub field_0: &'input [u8],
}

impl Encode for Key<'_> {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 32;
        size = input::add(size, input::elements_len(self.field_0.len(), 1)?)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(
            &[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xA9, 0x97, 0x92, 0x92, 0x4B, 0x6D, 0xE2, 0xAF, 0x25, 0x61, 0xEA, 0xB2,
                0xE1, 0xFD, 0xB2, 0xD9,
            ],
            output,
        )?;
        rest = input::write_prefix(self.field_0.len(), rest)?;
        rest = input::write_bytes(self.field_0, rest)?;
        Ok(rest)
    }
}

/// Decodes the entire encoded value of `SubtensorModule::UsedWork`.
pub fn decode(input: &[u8]) -> Result<u64, DecodeError> {
    fixed::complete(input, fixed::scalar::<u64>)
}
