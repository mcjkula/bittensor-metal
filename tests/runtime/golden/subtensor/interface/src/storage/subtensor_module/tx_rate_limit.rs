//! The storage entry `SubtensorModule::TxRateLimit`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `SubtensorModule::TxRateLimit`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0xA6, 0x0D, 0xAF, 0xA9, 0xAC, 0xB9, 0xB7, 0xB7, 0x6F, 0x9A, 0x4E, 0xEB, 0x63, 0xB9, 0x1B, 0x44,
];

/// Writes the storage key of `SubtensorModule::TxRateLimit` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::TxRateLimit`.
pub fn decode(input: &[u8]) -> Result<u64, DecodeError> {
    fixed::complete(input, fixed::scalar::<u64>)
}
