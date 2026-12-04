//! The storage entry `SubtensorModule::HasMigrationRun`.

use crate::fixed::{self, DecodeError};
use crate::input::{self, Encode, EncodeError, Lend};

/// The input of the key of the storage entry `SubtensorModule::HasMigrationRun`.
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
                0x05, 0x55, 0x68, 0x30, 0xAC, 0x12, 0x9E, 0xA8, 0x95, 0x10, 0xA6, 0x86, 0xAD, 0x69,
                0x6D, 0xE1, 0x31, 0xC4,
            ],
            output,
        )?;
        rest = input::write_prefix(self.field_0.len(), rest)?;
        rest = input::write_bytes(self.field_0, rest)?;
        Ok(rest)
    }
}

/// Decodes the entire encoded value of `SubtensorModule::HasMigrationRun`.
pub fn decode(input: &[u8]) -> Result<u8, DecodeError> {
    fixed::complete(input, fixed::boolean)
}
