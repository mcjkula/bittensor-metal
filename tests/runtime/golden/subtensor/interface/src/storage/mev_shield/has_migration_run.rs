//! The storage entry `MevShield::HasMigrationRun`.

use crate::fixed::{self, DecodeError};
use crate::input::{self, Encode, EncodeError, Lend};

/// The input of the key of the storage entry `MevShield::HasMigrationRun`.
#[derive(Debug, Clone, Copy)]
pub struct Key<'input> {
    /// The field `field_0`, of type `bounded_collections::bounded_vec::BoundedVec`.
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
                0x9E, 0x94, 0xFC, 0x9E, 0xCF, 0x3C, 0x8D, 0x51, 0xC7, 0xBA, 0xBA, 0x39, 0x08, 0x0F,
                0xB4, 0x33, 0x68, 0x30, 0xAC, 0x12, 0x9E, 0xA8, 0x95, 0x10, 0xA6, 0x86, 0xAD, 0x69,
                0x6D, 0xE1, 0x31, 0xC4,
            ],
            output,
        )?;
        rest = input::write_prefix(self.field_0.len(), rest)?;
        rest = input::write_bytes(self.field_0, rest)?;
        Ok(rest)
    }
}

/// Decodes the entire encoded value of `MevShield::HasMigrationRun`.
pub fn decode(input: &[u8]) -> Result<u8, DecodeError> {
    fixed::complete(input, fixed::boolean)
}
