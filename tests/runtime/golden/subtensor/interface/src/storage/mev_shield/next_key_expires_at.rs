//! The storage entry `MevShield::NextKeyExpiresAt`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `MevShield::NextKeyExpiresAt`.
pub const KEY: [u8; 32] = [
    0x9E, 0x94, 0xFC, 0x9E, 0xCF, 0x3C, 0x8D, 0x51, 0xC7, 0xBA, 0xBA, 0x39, 0x08, 0x0F, 0xB4, 0x33,
    0x6A, 0xE3, 0x11, 0x58, 0xA0, 0xCB, 0x74, 0xF7, 0x70, 0x75, 0xB3, 0x75, 0x27, 0xB0, 0x4F, 0x57,
];

/// Writes the storage key of `MevShield::NextKeyExpiresAt` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `MevShield::NextKeyExpiresAt`.
pub fn decode(input: &[u8]) -> Result<u32, DecodeError> {
    fixed::complete(input, fixed::scalar::<u32>)
}
