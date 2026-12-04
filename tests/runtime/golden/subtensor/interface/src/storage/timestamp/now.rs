//! The storage entry `Timestamp::Now`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `Timestamp::Now`.
pub const KEY: [u8; 32] = [
    0xF0, 0xC3, 0x65, 0xC3, 0xCF, 0x59, 0xD6, 0x71, 0xEB, 0x72, 0xDA, 0x0E, 0x7A, 0x41, 0x13, 0xC4,
    0x9F, 0x1F, 0x05, 0x15, 0xF4, 0x62, 0xCD, 0xCF, 0x84, 0xE0, 0xF1, 0xD6, 0x04, 0x5D, 0xFC, 0xBB,
];

/// Writes the storage key of `Timestamp::Now` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `Timestamp::Now`.
pub fn decode(input: &[u8]) -> Result<u64, DecodeError> {
    fixed::complete(input, fixed::scalar::<u64>)
}
