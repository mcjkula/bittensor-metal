//! The storage entry `Drand::OldestStoredRound`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `Drand::OldestStoredRound`.
pub const KEY: [u8; 32] = [
    0xA2, 0x85, 0xCD, 0xB6, 0x6E, 0x8B, 0x85, 0x24, 0xEA, 0x70, 0xB1, 0x69, 0x3C, 0x7B, 0x1E, 0x05,
    0xBC, 0x30, 0x94, 0x70, 0x83, 0xDC, 0x3A, 0x2C, 0xB9, 0xEB, 0x93, 0xB9, 0xDB, 0x7C, 0x6F, 0xBD,
];

/// Writes the storage key of `Drand::OldestStoredRound` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `Drand::OldestStoredRound`.
pub fn decode(input: &[u8]) -> Result<u64, DecodeError> {
    fixed::complete(input, fixed::scalar::<u64>)
}
