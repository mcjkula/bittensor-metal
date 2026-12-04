//! The storage entry `MevShield::MaxExtrinsicWeight`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `MevShield::MaxExtrinsicWeight`.
pub const KEY: [u8; 32] = [
    0x9E, 0x94, 0xFC, 0x9E, 0xCF, 0x3C, 0x8D, 0x51, 0xC7, 0xBA, 0xBA, 0x39, 0x08, 0x0F, 0xB4, 0x33,
    0xE3, 0xD4, 0x7B, 0x30, 0x1D, 0xB1, 0x53, 0x81, 0xE2, 0x0C, 0x9E, 0x39, 0x4C, 0x97, 0x2D, 0x0E,
];

/// Writes the storage key of `MevShield::MaxExtrinsicWeight` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `MevShield::MaxExtrinsicWeight`.
pub fn decode(input: &[u8]) -> Result<u64, DecodeError> {
    fixed::complete(input, fixed::scalar::<u64>)
}
