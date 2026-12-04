//! The storage entry `SubtensorModule::NetworkRegistrationLockId`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `SubtensorModule::NetworkRegistrationLockId`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0x82, 0x8D, 0x41, 0x6E, 0xD1, 0x21, 0x6E, 0x12, 0xAB, 0xBD, 0x34, 0x98, 0x3D, 0x9A, 0x85, 0xA7,
];

/// Writes the storage key of `SubtensorModule::NetworkRegistrationLockId` and returns its
/// length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::NetworkRegistrationLockId`.
pub fn decode(input: &[u8]) -> Result<u32, DecodeError> {
    fixed::complete(input, fixed::scalar::<u32>)
}
