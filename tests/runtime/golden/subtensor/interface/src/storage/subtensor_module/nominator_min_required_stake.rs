//! The storage entry `SubtensorModule::NominatorMinRequiredStake`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `SubtensorModule::NominatorMinRequiredStake`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0x60, 0x08, 0x28, 0xB7, 0x36, 0xCF, 0xD9, 0x77, 0xB2, 0x4A, 0x0D, 0x25, 0x28, 0xA8, 0xA2, 0xE8,
];

/// Writes the storage key of `SubtensorModule::NominatorMinRequiredStake` and returns its
/// length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::NominatorMinRequiredStake`.
pub fn decode(input: &[u8]) -> Result<u64, DecodeError> {
    fixed::complete(input, fixed::scalar::<u64>)
}
