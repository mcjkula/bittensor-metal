//! The storage entry `SubtensorModule::NumStakingColdkeys`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `SubtensorModule::NumStakingColdkeys`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0xFD, 0x1E, 0x21, 0x3E, 0x62, 0x7D, 0x3C, 0x5B, 0xB5, 0x48, 0x95, 0x50, 0x2D, 0xC7, 0x4C, 0x3F,
];

/// Writes the storage key of `SubtensorModule::NumStakingColdkeys` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::NumStakingColdkeys`.
pub fn decode(input: &[u8]) -> Result<u64, DecodeError> {
    fixed::complete(input, fixed::scalar::<u64>)
}
