//! The storage entry `SubtensorModule::FlowEmaSmoothingFactor`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `SubtensorModule::FlowEmaSmoothingFactor`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0x37, 0x33, 0x54, 0xFA, 0x23, 0xFC, 0xA6, 0x80, 0xF5, 0xB9, 0xE5, 0x9C, 0xBC, 0x7A, 0x51, 0x27,
];

/// Writes the storage key of `SubtensorModule::FlowEmaSmoothingFactor` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::FlowEmaSmoothingFactor`.
pub fn decode(input: &[u8]) -> Result<u64, DecodeError> {
    fixed::complete(input, fixed::scalar::<u64>)
}
