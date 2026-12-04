//! The storage entry `SubtensorModule::NetworkRateLimit`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `SubtensorModule::NetworkRateLimit`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0x94, 0x32, 0xD3, 0x47, 0xDB, 0x1C, 0xB7, 0x0C, 0xE5, 0x15, 0xB7, 0xA0, 0x97, 0xBB, 0x84, 0xD9,
];

/// Writes the storage key of `SubtensorModule::NetworkRateLimit` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::NetworkRateLimit`.
pub fn decode(input: &[u8]) -> Result<u64, DecodeError> {
    fixed::complete(input, fixed::scalar::<u64>)
}
