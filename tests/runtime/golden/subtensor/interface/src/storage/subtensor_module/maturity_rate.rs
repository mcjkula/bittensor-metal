//! The storage entry `SubtensorModule::MaturityRate`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `SubtensorModule::MaturityRate`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0xFE, 0xE4, 0xFE, 0xDB, 0xA0, 0x75, 0xF0, 0xCD, 0x6D, 0xAE, 0xA1, 0x64, 0x18, 0x1E, 0xD3, 0xCB,
];

/// Writes the storage key of `SubtensorModule::MaturityRate` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::MaturityRate`.
pub fn decode(input: &[u8]) -> Result<u64, DecodeError> {
    fixed::complete(input, fixed::scalar::<u64>)
}
