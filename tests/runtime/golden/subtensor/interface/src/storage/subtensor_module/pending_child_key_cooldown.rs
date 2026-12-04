//! The storage entry `SubtensorModule::PendingChildKeyCooldown`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `SubtensorModule::PendingChildKeyCooldown`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0x50, 0x3E, 0x4F, 0xE5, 0xF1, 0x39, 0xCA, 0xE8, 0xB9, 0xD0, 0x45, 0xE8, 0x2E, 0x1C, 0x83, 0xA2,
];

/// Writes the storage key of `SubtensorModule::PendingChildKeyCooldown` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::PendingChildKeyCooldown`.
pub fn decode(input: &[u8]) -> Result<u64, DecodeError> {
    fixed::complete(input, fixed::scalar::<u64>)
}
