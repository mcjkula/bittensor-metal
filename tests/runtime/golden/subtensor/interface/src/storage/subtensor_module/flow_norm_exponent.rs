//! The storage entry `SubtensorModule::FlowNormExponent`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::substrate_fixed::fixed_u128::FixedU128;

/// The key of the storage entry `SubtensorModule::FlowNormExponent`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0x7E, 0x29, 0xA7, 0x80, 0x3A, 0xCE, 0x49, 0x6E, 0x1A, 0x22, 0x26, 0xBD, 0x3C, 0x77, 0xFE, 0xBB,
];

/// Writes the storage key of `SubtensorModule::FlowNormExponent` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::FlowNormExponent`.
pub fn decode(input: &[u8]) -> Result<FixedU128, DecodeError> {
    fixed::complete(input, FixedU128::decode)
}
