//! The storage entry `SubtensorModule::TxChildkeyTakeRateLimit`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `SubtensorModule::TxChildkeyTakeRateLimit`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0x16, 0x84, 0xE0, 0x04, 0xC1, 0x99, 0x0C, 0x78, 0x84, 0xDD, 0x94, 0x64, 0x7E, 0xE7, 0x47, 0x05,
];

/// Writes the storage key of `SubtensorModule::TxChildkeyTakeRateLimit` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::TxChildkeyTakeRateLimit`.
pub fn decode(input: &[u8]) -> Result<u64, DecodeError> {
    fixed::complete(input, fixed::scalar::<u64>)
}
