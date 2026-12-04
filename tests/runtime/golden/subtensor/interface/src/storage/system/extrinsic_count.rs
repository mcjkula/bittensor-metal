//! The storage entry `System::ExtrinsicCount`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `System::ExtrinsicCount`.
pub const KEY: [u8; 32] = [
    0x26, 0xAA, 0x39, 0x4E, 0xEA, 0x56, 0x30, 0xE0, 0x7C, 0x48, 0xAE, 0x0C, 0x95, 0x58, 0xCE, 0xF7,
    0xBD, 0xC0, 0xBD, 0x30, 0x3E, 0x98, 0x55, 0x81, 0x3A, 0xA8, 0xA3, 0x0D, 0x4E, 0xFC, 0x51, 0x12,
];

/// Writes the storage key of `System::ExtrinsicCount` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `System::ExtrinsicCount`.
pub fn decode(input: &[u8]) -> Result<u32, DecodeError> {
    fixed::complete(input, fixed::scalar::<u32>)
}
