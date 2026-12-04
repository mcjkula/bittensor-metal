//! The storage entry `SubtensorModule::EmissionGateBar`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::substrate_fixed::fixed_u128::FixedU128;

/// The key of the storage entry `SubtensorModule::EmissionGateBar`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0x7C, 0x9B, 0x0D, 0x29, 0x64, 0xCC, 0x73, 0xE7, 0x51, 0x96, 0x76, 0xC3, 0xCC, 0x4D, 0x5D, 0xF9,
];

/// Writes the storage key of `SubtensorModule::EmissionGateBar` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::EmissionGateBar`.
pub fn decode(input: &[u8]) -> Result<FixedU128, DecodeError> {
    fixed::complete(input, FixedU128::decode)
}
