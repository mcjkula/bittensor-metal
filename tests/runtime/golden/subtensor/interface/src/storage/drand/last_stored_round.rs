//! The storage entry `Drand::LastStoredRound`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `Drand::LastStoredRound`.
pub const KEY: [u8; 32] = [
    0xA2, 0x85, 0xCD, 0xB6, 0x6E, 0x8B, 0x85, 0x24, 0xEA, 0x70, 0xB1, 0x69, 0x3C, 0x7B, 0x1E, 0x05,
    0x08, 0x7F, 0x3D, 0xD6, 0xE0, 0xCE, 0xDE, 0xD0, 0xE3, 0x88, 0xDD, 0x34, 0xF8, 0x10, 0xA7, 0x3D,
];

/// Writes the storage key of `Drand::LastStoredRound` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `Drand::LastStoredRound`.
pub fn decode(input: &[u8]) -> Result<u64, DecodeError> {
    fixed::complete(input, fixed::scalar::<u64>)
}
