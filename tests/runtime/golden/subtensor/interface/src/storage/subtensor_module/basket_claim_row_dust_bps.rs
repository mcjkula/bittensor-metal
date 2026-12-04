//! The storage entry `SubtensorModule::BasketClaimRowDustBps`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `SubtensorModule::BasketClaimRowDustBps`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0x4D, 0x81, 0x4B, 0x03, 0xF5, 0xD7, 0x23, 0x92, 0xD0, 0x58, 0x0A, 0x4C, 0x87, 0xF5, 0xBA, 0x01,
];

/// Writes the storage key of `SubtensorModule::BasketClaimRowDustBps` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::BasketClaimRowDustBps`.
pub fn decode(input: &[u8]) -> Result<u16, DecodeError> {
    fixed::complete(input, fixed::scalar::<u16>)
}
