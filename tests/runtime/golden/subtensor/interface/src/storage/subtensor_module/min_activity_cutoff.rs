//! The storage entry `SubtensorModule::MinActivityCutoff`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `SubtensorModule::MinActivityCutoff`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0x35, 0xE5, 0xCF, 0x72, 0xD7, 0x60, 0x25, 0x61, 0x1C, 0x83, 0x0E, 0xF9, 0xCC, 0xA0, 0xA6, 0xA0,
];

/// Writes the storage key of `SubtensorModule::MinActivityCutoff` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::MinActivityCutoff`.
pub fn decode(input: &[u8]) -> Result<u16, DecodeError> {
    fixed::complete(input, fixed::scalar::<u16>)
}
