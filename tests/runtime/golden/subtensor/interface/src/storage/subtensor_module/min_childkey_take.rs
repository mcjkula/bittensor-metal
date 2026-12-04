//! The storage entry `SubtensorModule::MinChildkeyTake`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::sp_arithmetic::per_things::per_u16::PerU16;

/// The key of the storage entry `SubtensorModule::MinChildkeyTake`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0xF1, 0x4F, 0x14, 0xD9, 0x03, 0xE9, 0x99, 0x40, 0x45, 0xFF, 0x19, 0x02, 0xB3, 0xE5, 0x13, 0xDC,
];

/// Writes the storage key of `SubtensorModule::MinChildkeyTake` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::MinChildkeyTake`.
pub fn decode(input: &[u8]) -> Result<PerU16, DecodeError> {
    fixed::complete(input, PerU16::decode)
}
