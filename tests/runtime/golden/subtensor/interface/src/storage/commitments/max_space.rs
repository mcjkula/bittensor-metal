//! The storage entry `Commitments::MaxSpace`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `Commitments::MaxSpace`.
pub const KEY: [u8; 32] = [
    0xCA, 0x40, 0x72, 0x06, 0xEC, 0x1A, 0xB7, 0x26, 0xB2, 0x63, 0x6C, 0x4B, 0x14, 0x5A, 0xC2, 0x87,
    0x19, 0xA2, 0xFE, 0x4F, 0x4D, 0x3A, 0xA7, 0x39, 0xA6, 0x53, 0xED, 0xFF, 0x34, 0xE7, 0xF3, 0xAE,
];

/// Writes the storage key of `Commitments::MaxSpace` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `Commitments::MaxSpace`.
pub fn decode(input: &[u8]) -> Result<u32, DecodeError> {
    fixed::complete(input, fixed::scalar::<u32>)
}
