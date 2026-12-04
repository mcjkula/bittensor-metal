//! The storage entry `SubtensorModule::BasketTradeRefillBlocks`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `SubtensorModule::BasketTradeRefillBlocks`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0x01, 0x26, 0xA4, 0xCC, 0xCA, 0x24, 0x8B, 0x13, 0x58, 0x2B, 0xED, 0xC9, 0x17, 0x09, 0x89, 0xE7,
];

/// Writes the storage key of `SubtensorModule::BasketTradeRefillBlocks` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::BasketTradeRefillBlocks`.
pub fn decode(input: &[u8]) -> Result<u64, DecodeError> {
    fixed::complete(input, fixed::scalar::<u64>)
}
