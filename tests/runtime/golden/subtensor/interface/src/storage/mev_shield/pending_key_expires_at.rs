//! The storage entry `MevShield::PendingKeyExpiresAt`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `MevShield::PendingKeyExpiresAt`.
pub const KEY: [u8; 32] = [
    0x9E, 0x94, 0xFC, 0x9E, 0xCF, 0x3C, 0x8D, 0x51, 0xC7, 0xBA, 0xBA, 0x39, 0x08, 0x0F, 0xB4, 0x33,
    0xF1, 0x99, 0x5E, 0xE5, 0xD3, 0xA7, 0x9D, 0xD4, 0xF8, 0x57, 0x6C, 0x9F, 0x7B, 0x2A, 0x4F, 0x52,
];

/// Writes the storage key of `MevShield::PendingKeyExpiresAt` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `MevShield::PendingKeyExpiresAt`.
pub fn decode(input: &[u8]) -> Result<u32, DecodeError> {
    fixed::complete(input, fixed::scalar::<u32>)
}
