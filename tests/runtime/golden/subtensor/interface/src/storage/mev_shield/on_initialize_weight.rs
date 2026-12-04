//! The storage entry `MevShield::OnInitializeWeight`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `MevShield::OnInitializeWeight`.
pub const KEY: [u8; 32] = [
    0x9E, 0x94, 0xFC, 0x9E, 0xCF, 0x3C, 0x8D, 0x51, 0xC7, 0xBA, 0xBA, 0x39, 0x08, 0x0F, 0xB4, 0x33,
    0x0D, 0x8C, 0x98, 0xB0, 0x20, 0xF9, 0x71, 0x47, 0xE3, 0x9F, 0xC6, 0x1C, 0x22, 0xD9, 0xDC, 0xAD,
];

/// Writes the storage key of `MevShield::OnInitializeWeight` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `MevShield::OnInitializeWeight`.
pub fn decode(input: &[u8]) -> Result<u64, DecodeError> {
    fixed::complete(input, fixed::scalar::<u64>)
}
