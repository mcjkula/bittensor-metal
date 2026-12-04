//! The storage entry `SubtensorModule::SubnetMovingAlpha`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::substrate_fixed::fixed_i128::FixedI128;

/// The key of the storage entry `SubtensorModule::SubnetMovingAlpha`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0x65, 0xEF, 0x4B, 0x63, 0x11, 0x93, 0x37, 0x43, 0xA0, 0x27, 0xC3, 0x60, 0x2F, 0xBA, 0xBE, 0x20,
];

/// Writes the storage key of `SubtensorModule::SubnetMovingAlpha` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::SubnetMovingAlpha`.
pub fn decode(input: &[u8]) -> Result<FixedI128, DecodeError> {
    fixed::complete(input, FixedI128::decode)
}
