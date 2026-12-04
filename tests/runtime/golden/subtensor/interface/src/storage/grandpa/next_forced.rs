//! The storage entry `Grandpa::NextForced`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `Grandpa::NextForced`.
pub const KEY: [u8; 32] = [
    0x5F, 0x9C, 0xC4, 0x5B, 0x7A, 0x00, 0xC5, 0x89, 0x93, 0x61, 0xE1, 0xC6, 0x09, 0x96, 0x78, 0xDC,
    0x01, 0xD7, 0x81, 0x81, 0x26, 0xBD, 0x9B, 0x30, 0x74, 0x80, 0x3E, 0x91, 0xF4, 0xC9, 0x1B, 0x59,
];

/// Writes the storage key of `Grandpa::NextForced` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `Grandpa::NextForced`.
pub fn decode(input: &[u8]) -> Result<u32, DecodeError> {
    fixed::complete(input, fixed::scalar::<u32>)
}
