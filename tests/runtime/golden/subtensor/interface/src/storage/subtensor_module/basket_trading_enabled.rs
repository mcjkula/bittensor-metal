//! The storage entry `SubtensorModule::BasketTradingEnabled`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `SubtensorModule::BasketTradingEnabled`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0xBC, 0x75, 0xFE, 0xFF, 0xBE, 0xDA, 0xC6, 0x87, 0x94, 0xFA, 0xFC, 0xB7, 0xAC, 0x19, 0xDC, 0x60,
];

/// Writes the storage key of `SubtensorModule::BasketTradingEnabled` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::BasketTradingEnabled`.
pub fn decode(input: &[u8]) -> Result<u8, DecodeError> {
    fixed::complete(input, fixed::boolean)
}
