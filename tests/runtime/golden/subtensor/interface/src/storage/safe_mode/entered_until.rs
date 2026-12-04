//! The storage entry `SafeMode::EnteredUntil`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `SafeMode::EnteredUntil`.
pub const KEY: [u8; 32] = [
    0xF3, 0x5B, 0x44, 0x95, 0x1B, 0x86, 0x06, 0x9D, 0x92, 0x73, 0xA9, 0x61, 0xF1, 0xE3, 0xFB, 0xEB,
    0x1F, 0xD1, 0xAE, 0x5C, 0x7C, 0x15, 0x44, 0x3B, 0xED, 0xF0, 0x31, 0x1E, 0x15, 0x1A, 0x2A, 0x4A,
];

/// Writes the storage key of `SafeMode::EnteredUntil` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SafeMode::EnteredUntil`.
pub fn decode(input: &[u8]) -> Result<u32, DecodeError> {
    fixed::complete(input, fixed::scalar::<u32>)
}
