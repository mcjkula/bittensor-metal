//! The storage entry `SubtensorModule::MaxEpochsPerBlock`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `SubtensorModule::MaxEpochsPerBlock`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0x4E, 0xBD, 0x9A, 0x35, 0x9F, 0x3C, 0xE3, 0x11, 0xDC, 0xCE, 0x73, 0xCE, 0x8F, 0xD4, 0xC9, 0x68,
];

/// Writes the storage key of `SubtensorModule::MaxEpochsPerBlock` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::MaxEpochsPerBlock`.
pub fn decode(input: &[u8]) -> Result<u8, DecodeError> {
    fixed::complete(input, fixed::scalar::<u8>)
}
