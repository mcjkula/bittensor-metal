//! The storage entry `SubtensorModule::NetworkRegistrationStartBlock`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `SubtensorModule::NetworkRegistrationStartBlock`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0x45, 0x07, 0x57, 0xA3, 0x3D, 0x9E, 0xE7, 0x31, 0x39, 0x12, 0x10, 0x04, 0xB3, 0xB1, 0x0B, 0x2E,
];

/// Writes the storage key of `SubtensorModule::NetworkRegistrationStartBlock` and returns its
/// length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::NetworkRegistrationStartBlock`.
pub fn decode(input: &[u8]) -> Result<u64, DecodeError> {
    fixed::complete(input, fixed::scalar::<u64>)
}
