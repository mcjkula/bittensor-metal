//! The storage entry `SubtensorModule::SubnetEmissionWeightsRateLimit`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `SubtensorModule::SubnetEmissionWeightsRateLimit`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0xA3, 0x1B, 0x20, 0x7C, 0xF2, 0x39, 0x1B, 0x66, 0xF1, 0x18, 0x1A, 0x7A, 0x35, 0x15, 0xAC, 0x1D,
];

/// Writes the storage key of `SubtensorModule::SubnetEmissionWeightsRateLimit` and returns its
/// length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::SubnetEmissionWeightsRateLimit`.
pub fn decode(input: &[u8]) -> Result<u64, DecodeError> {
    fixed::complete(input, fixed::scalar::<u64>)
}
