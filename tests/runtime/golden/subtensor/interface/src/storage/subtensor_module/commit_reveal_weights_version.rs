//! The storage entry `SubtensorModule::CommitRevealWeightsVersion`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `SubtensorModule::CommitRevealWeightsVersion`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0x70, 0xD1, 0xDA, 0x21, 0x92, 0x6E, 0x4E, 0x8E, 0xFD, 0xFB, 0x49, 0x7E, 0xE5, 0x08, 0xD6, 0x11,
];

/// Writes the storage key of `SubtensorModule::CommitRevealWeightsVersion` and returns its
/// length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::CommitRevealWeightsVersion`.
pub fn decode(input: &[u8]) -> Result<u16, DecodeError> {
    fixed::complete(input, fixed::scalar::<u16>)
}
