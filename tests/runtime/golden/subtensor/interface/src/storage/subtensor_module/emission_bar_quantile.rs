//! The storage entry `SubtensorModule::EmissionBarQuantile`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::substrate_fixed::fixed_u128::FixedU128;

/// The key of the storage entry `SubtensorModule::EmissionBarQuantile`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0xA7, 0x72, 0x00, 0x7D, 0xDE, 0x2E, 0xD6, 0x3E, 0x0F, 0x21, 0xB5, 0xF9, 0xD7, 0xF1, 0x66, 0x50,
];

/// Writes the storage key of `SubtensorModule::EmissionBarQuantile` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::EmissionBarQuantile`.
pub fn decode(input: &[u8]) -> Result<FixedU128, DecodeError> {
    fixed::complete(input, FixedU128::decode)
}
