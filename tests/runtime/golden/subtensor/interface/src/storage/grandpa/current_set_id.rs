//! The storage entry `Grandpa::CurrentSetId`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `Grandpa::CurrentSetId`.
pub const KEY: [u8; 32] = [
    0x5F, 0x9C, 0xC4, 0x5B, 0x7A, 0x00, 0xC5, 0x89, 0x93, 0x61, 0xE1, 0xC6, 0x09, 0x96, 0x78, 0xDC,
    0x8A, 0x2D, 0x09, 0x46, 0x3E, 0xFF, 0xCC, 0x78, 0xA2, 0x2D, 0x75, 0xB9, 0xCB, 0x87, 0xDF, 0xFC,
];

/// Writes the storage key of `Grandpa::CurrentSetId` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `Grandpa::CurrentSetId`.
pub fn decode(input: &[u8]) -> Result<u64, DecodeError> {
    fixed::complete(input, fixed::scalar::<u64>)
}
