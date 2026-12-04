//! The storage entry `SubtensorModule::DissolveNetworkScheduleDuration`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `SubtensorModule::DissolveNetworkScheduleDuration`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0xAB, 0xCA, 0x7C, 0xAA, 0xA9, 0x71, 0x9F, 0x66, 0x25, 0xC9, 0x90, 0x79, 0x4B, 0xBB, 0x96, 0x80,
];

/// Writes the storage key of `SubtensorModule::DissolveNetworkScheduleDuration` and returns its
/// length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::DissolveNetworkScheduleDuration`.
pub fn decode(input: &[u8]) -> Result<u32, DecodeError> {
    fixed::complete(input, fixed::scalar::<u32>)
}
