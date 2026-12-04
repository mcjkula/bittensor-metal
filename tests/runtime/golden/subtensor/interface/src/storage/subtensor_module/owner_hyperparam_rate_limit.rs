//! The storage entry `SubtensorModule::OwnerHyperparamRateLimit`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `SubtensorModule::OwnerHyperparamRateLimit`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0xB0, 0xDE, 0x68, 0x01, 0x7B, 0xCC, 0xC1, 0x2A, 0xD7, 0xDC, 0x7C, 0x63, 0x08, 0xF7, 0x46, 0xA7,
];

/// Writes the storage key of `SubtensorModule::OwnerHyperparamRateLimit` and returns its
/// length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::OwnerHyperparamRateLimit`.
pub fn decode(input: &[u8]) -> Result<u16, DecodeError> {
    fixed::complete(input, fixed::scalar::<u16>)
}
