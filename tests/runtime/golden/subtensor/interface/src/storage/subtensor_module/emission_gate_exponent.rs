//! The storage entry `SubtensorModule::EmissionGateExponent`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::substrate_fixed::fixed_u128::FixedU128;

/// The key of the storage entry `SubtensorModule::EmissionGateExponent`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0x88, 0xC7, 0x0E, 0x8D, 0xD0, 0xCF, 0x4A, 0xF3, 0xAE, 0xB9, 0x77, 0xBA, 0x2E, 0xEE, 0x1D, 0xF4,
];

/// Writes the storage key of `SubtensorModule::EmissionGateExponent` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::EmissionGateExponent`.
pub fn decode(input: &[u8]) -> Result<FixedU128, DecodeError> {
    fixed::complete(input, FixedU128::decode)
}
