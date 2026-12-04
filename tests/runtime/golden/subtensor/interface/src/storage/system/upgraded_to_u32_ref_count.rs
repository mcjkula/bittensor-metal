//! The storage entry `System::UpgradedToU32RefCount`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `System::UpgradedToU32RefCount`.
pub const KEY: [u8; 32] = [
    0x26, 0xAA, 0x39, 0x4E, 0xEA, 0x56, 0x30, 0xE0, 0x7C, 0x48, 0xAE, 0x0C, 0x95, 0x58, 0xCE, 0xF7,
    0x56, 0x84, 0xA0, 0x22, 0xA3, 0x4D, 0xD8, 0xBF, 0xA2, 0xBA, 0xAF, 0x44, 0xF1, 0x72, 0xB7, 0x10,
];

/// Writes the storage key of `System::UpgradedToU32RefCount` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `System::UpgradedToU32RefCount`.
pub fn decode(input: &[u8]) -> Result<u8, DecodeError> {
    fixed::complete(input, fixed::boolean)
}
