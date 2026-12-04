//! The storage entry `SubtensorModule::BasketMinTradeTao`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `SubtensorModule::BasketMinTradeTao`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0x98, 0xFB, 0x94, 0xBE, 0xDA, 0x2B, 0xCA, 0xED, 0x72, 0x0E, 0xDE, 0x7C, 0x07, 0x05, 0xCD, 0xB3,
];

/// Writes the storage key of `SubtensorModule::BasketMinTradeTao` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::BasketMinTradeTao`.
pub fn decode(input: &[u8]) -> Result<u64, DecodeError> {
    fixed::complete(input, fixed::scalar::<u64>)
}
