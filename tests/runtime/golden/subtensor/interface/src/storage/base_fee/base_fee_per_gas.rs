//! The storage entry `BaseFee::BaseFeePerGas`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::primitive_types::u256;

/// The key of the storage entry `BaseFee::BaseFeePerGas`.
pub const KEY: [u8; 32] = [
    0xC1, 0xFE, 0xF3, 0xB7, 0x20, 0x7C, 0x11, 0xA5, 0x2D, 0xF1, 0x3C, 0x12, 0x88, 0x4E, 0x77, 0x26,
    0x38, 0x64, 0xAD, 0xE2, 0x43, 0xC6, 0x42, 0x79, 0x3E, 0xBC, 0xFE, 0x9E, 0x16, 0xF4, 0x54, 0xCA,
];

/// Writes the storage key of `BaseFee::BaseFeePerGas` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `BaseFee::BaseFeePerGas`.
pub fn decode(input: &[u8]) -> Result<u256::U256, DecodeError> {
    fixed::complete(input, u256::U256::decode)
}
