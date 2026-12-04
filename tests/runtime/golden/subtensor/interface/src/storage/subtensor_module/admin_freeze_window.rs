//! The storage entry `SubtensorModule::AdminFreezeWindow`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `SubtensorModule::AdminFreezeWindow`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0xA3, 0x3F, 0x38, 0x6F, 0x70, 0xFB, 0x01, 0x9C, 0x63, 0x60, 0x5A, 0x60, 0x7B, 0x69, 0x25, 0x32,
];

/// Writes the storage key of `SubtensorModule::AdminFreezeWindow` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::AdminFreezeWindow`.
pub fn decode(input: &[u8]) -> Result<u16, DecodeError> {
    fixed::complete(input, fixed::scalar::<u16>)
}
