//! The storage entry `SubtensorModule::MinDelegateTake`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::sp_arithmetic::per_things::per_u16::PerU16;

/// The key of the storage entry `SubtensorModule::MinDelegateTake`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0xE7, 0x03, 0xF0, 0x54, 0xB9, 0x3B, 0x8E, 0x22, 0x26, 0x43, 0x75, 0x66, 0xD5, 0x54, 0x72, 0xDD,
];

/// Writes the storage key of `SubtensorModule::MinDelegateTake` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::MinDelegateTake`.
pub fn decode(input: &[u8]) -> Result<PerU16, DecodeError> {
    fixed::complete(input, PerU16::decode)
}
