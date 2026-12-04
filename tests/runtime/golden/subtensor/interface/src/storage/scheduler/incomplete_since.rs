//! The storage entry `Scheduler::IncompleteSince`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `Scheduler::IncompleteSince`.
pub const KEY: [u8; 32] = [
    0x3D, 0xB7, 0xA2, 0x4C, 0xFD, 0xC9, 0xDE, 0x78, 0x59, 0x74, 0x74, 0x6C, 0x14, 0xA9, 0x9D, 0xF9,
    0xF7, 0xBE, 0x9B, 0x0B, 0xF1, 0x6F, 0x84, 0xE5, 0x59, 0xA5, 0x81, 0x01, 0xC8, 0x91, 0xD5, 0x23,
];

/// Writes the storage key of `Scheduler::IncompleteSince` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `Scheduler::IncompleteSince`.
pub fn decode(input: &[u8]) -> Result<u32, DecodeError> {
    fixed::complete(input, fixed::scalar::<u32>)
}
