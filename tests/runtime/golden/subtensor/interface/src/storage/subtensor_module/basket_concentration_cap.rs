//! The storage entry `SubtensorModule::BasketConcentrationCap`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `SubtensorModule::BasketConcentrationCap`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0x76, 0xF5, 0xAC, 0xD8, 0xE0, 0x1D, 0xF5, 0x64, 0x18, 0x55, 0x76, 0xD0, 0x62, 0xB0, 0x45, 0x4B,
];

/// Writes the storage key of `SubtensorModule::BasketConcentrationCap` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::BasketConcentrationCap`.
pub fn decode(input: &[u8]) -> Result<u16, DecodeError> {
    fixed::complete(input, fixed::scalar::<u16>)
}
