//! The storage entry `Drand::NextUnsignedAt`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `Drand::NextUnsignedAt`.
pub const KEY: [u8; 32] = [
    0xA2, 0x85, 0xCD, 0xB6, 0x6E, 0x8B, 0x85, 0x24, 0xEA, 0x70, 0xB1, 0x69, 0x3C, 0x7B, 0x1E, 0x05,
    0x49, 0x75, 0x59, 0x1B, 0x7D, 0x2A, 0x09, 0xCD, 0xE4, 0xF1, 0xB1, 0xD9, 0x45, 0x32, 0x04, 0x66,
];

/// Writes the storage key of `Drand::NextUnsignedAt` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `Drand::NextUnsignedAt`.
pub fn decode(input: &[u8]) -> Result<u32, DecodeError> {
    fixed::complete(input, fixed::scalar::<u32>)
}
