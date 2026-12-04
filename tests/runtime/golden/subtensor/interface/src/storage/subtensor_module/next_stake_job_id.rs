//! The storage entry `SubtensorModule::NextStakeJobId`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `SubtensorModule::NextStakeJobId`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0xD8, 0x4F, 0xA6, 0x1F, 0x49, 0x9C, 0x17, 0x07, 0xC4, 0x7F, 0x78, 0x69, 0xDD, 0x7E, 0xE3, 0x4E,
];

/// Writes the storage key of `SubtensorModule::NextStakeJobId` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::NextStakeJobId`.
pub fn decode(input: &[u8]) -> Result<u64, DecodeError> {
    fixed::complete(input, fixed::scalar::<u64>)
}
