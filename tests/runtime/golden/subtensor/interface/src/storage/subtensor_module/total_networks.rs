//! The storage entry `SubtensorModule::TotalNetworks`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `SubtensorModule::TotalNetworks`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0x5F, 0x3B, 0xB7, 0xBC, 0xD0, 0xA0, 0x76, 0xA4, 0x8A, 0xBF, 0x8C, 0x25, 0x6D, 0x22, 0x17, 0x21,
];

/// Writes the storage key of `SubtensorModule::TotalNetworks` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::TotalNetworks`.
pub fn decode(input: &[u8]) -> Result<u16, DecodeError> {
    fixed::complete(input, fixed::scalar::<u16>)
}
