//! The storage entry `SubtensorModule::MaxChildkeyTake`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::sp_arithmetic::per_things::per_u16::PerU16;

/// The key of the storage entry `SubtensorModule::MaxChildkeyTake`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0xDB, 0xA0, 0x18, 0x85, 0x9C, 0xAB, 0x7E, 0x98, 0x9F, 0x77, 0x66, 0x94, 0x57, 0xB3, 0x94, 0xBE,
];

/// Writes the storage key of `SubtensorModule::MaxChildkeyTake` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::MaxChildkeyTake`.
pub fn decode(input: &[u8]) -> Result<PerU16, DecodeError> {
    fixed::complete(input, PerU16::decode)
}
