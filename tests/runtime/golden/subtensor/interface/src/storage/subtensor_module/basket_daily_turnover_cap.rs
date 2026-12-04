//! The storage entry `SubtensorModule::BasketDailyTurnoverCap`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `SubtensorModule::BasketDailyTurnoverCap`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0x73, 0xDE, 0xF7, 0x0A, 0x80, 0x9B, 0x5A, 0xAD, 0x3F, 0xBE, 0x9A, 0xD3, 0x8A, 0x41, 0x8C, 0x98,
];

/// Writes the storage key of `SubtensorModule::BasketDailyTurnoverCap` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::BasketDailyTurnoverCap`.
pub fn decode(input: &[u8]) -> Result<u16, DecodeError> {
    fixed::complete(input, fixed::scalar::<u16>)
}
