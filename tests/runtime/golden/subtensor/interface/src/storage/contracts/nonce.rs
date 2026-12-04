//! The storage entry `Contracts::Nonce`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `Contracts::Nonce`.
pub const KEY: [u8; 32] = [
    0x43, 0x42, 0x19, 0x3E, 0x49, 0x6F, 0xAB, 0x7E, 0xC5, 0x9D, 0x61, 0x5E, 0xD0, 0xDC, 0x55, 0x30,
    0x71, 0x83, 0x68, 0xA0, 0xAC, 0xE3, 0x6E, 0x2B, 0x1B, 0x8B, 0x6D, 0xBD, 0x7F, 0x80, 0x93, 0xC0,
];

/// Writes the storage key of `Contracts::Nonce` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `Contracts::Nonce`.
pub fn decode(input: &[u8]) -> Result<u64, DecodeError> {
    fixed::complete(input, fixed::scalar::<u64>)
}
