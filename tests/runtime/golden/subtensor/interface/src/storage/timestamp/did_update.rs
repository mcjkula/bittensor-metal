//! The storage entry `Timestamp::DidUpdate`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `Timestamp::DidUpdate`.
pub const KEY: [u8; 32] = [
    0xF0, 0xC3, 0x65, 0xC3, 0xCF, 0x59, 0xD6, 0x71, 0xEB, 0x72, 0xDA, 0x0E, 0x7A, 0x41, 0x13, 0xC4,
    0xBB, 0xD1, 0x08, 0xC4, 0x89, 0x99, 0x64, 0xF7, 0x07, 0xFD, 0xAF, 0xFB, 0x82, 0x63, 0x60, 0x65,
];

/// Writes the storage key of `Timestamp::DidUpdate` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `Timestamp::DidUpdate`.
pub fn decode(input: &[u8]) -> Result<u8, DecodeError> {
    fixed::complete(input, fixed::boolean)
}
