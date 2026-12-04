//! The storage entry `SubtensorModule::NextSubnetLeaseId`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `SubtensorModule::NextSubnetLeaseId`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0xE0, 0x49, 0x0A, 0x59, 0x51, 0x5E, 0x75, 0x66, 0x81, 0xE1, 0x56, 0xB5, 0x11, 0x28, 0xBA, 0xA8,
];

/// Writes the storage key of `SubtensorModule::NextSubnetLeaseId` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::NextSubnetLeaseId`.
pub fn decode(input: &[u8]) -> Result<u32, DecodeError> {
    fixed::complete(input, fixed::scalar::<u32>)
}
