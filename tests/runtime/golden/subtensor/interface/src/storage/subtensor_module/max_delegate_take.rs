//! The storage entry `SubtensorModule::MaxDelegateTake`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::sp_arithmetic::per_things::per_u16::PerU16;

/// The key of the storage entry `SubtensorModule::MaxDelegateTake`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0xD0, 0x05, 0x4F, 0x7A, 0xB1, 0x83, 0x1B, 0x95, 0x7E, 0x98, 0x88, 0xAC, 0x9C, 0x21, 0xF1, 0xE3,
];

/// Writes the storage key of `SubtensorModule::MaxDelegateTake` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::MaxDelegateTake`.
pub fn decode(input: &[u8]) -> Result<PerU16, DecodeError> {
    fixed::complete(input, PerU16::decode)
}
