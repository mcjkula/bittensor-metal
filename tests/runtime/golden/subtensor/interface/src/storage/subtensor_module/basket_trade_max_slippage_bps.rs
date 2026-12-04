//! The storage entry `SubtensorModule::BasketTradeMaxSlippageBps`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `SubtensorModule::BasketTradeMaxSlippageBps`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0xA1, 0xEE, 0x58, 0x40, 0xC1, 0xC5, 0x2F, 0x46, 0x50, 0xAE, 0x05, 0x49, 0x4E, 0xAD, 0x20, 0xB8,
];

/// Writes the storage key of `SubtensorModule::BasketTradeMaxSlippageBps` and returns its
/// length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::BasketTradeMaxSlippageBps`.
pub fn decode(input: &[u8]) -> Result<u16, DecodeError> {
    fixed::complete(input, fixed::scalar::<u16>)
}
