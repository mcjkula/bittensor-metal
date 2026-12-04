//! The storage entry `System::UpgradedToTripleRefCount`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `System::UpgradedToTripleRefCount`.
pub const KEY: [u8; 32] = [
    0x26, 0xAA, 0x39, 0x4E, 0xEA, 0x56, 0x30, 0xE0, 0x7C, 0x48, 0xAE, 0x0C, 0x95, 0x58, 0xCE, 0xF7,
    0xA7, 0xFD, 0x6C, 0x28, 0x83, 0x6B, 0x9A, 0x28, 0x52, 0x2D, 0xC9, 0x24, 0x11, 0x0C, 0xF4, 0x39,
];

/// Writes the storage key of `System::UpgradedToTripleRefCount` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `System::UpgradedToTripleRefCount`.
pub fn decode(input: &[u8]) -> Result<u8, DecodeError> {
    fixed::complete(input, fixed::boolean)
}
