//! The storage entry `SubtensorModule::BasketClaimRowDustCapTao`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `SubtensorModule::BasketClaimRowDustCapTao`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0xF9, 0xEF, 0x3C, 0xD6, 0x64, 0xF7, 0xAA, 0x81, 0x8B, 0x1A, 0x63, 0x67, 0x74, 0xE4, 0x75, 0x9F,
];

/// Writes the storage key of `SubtensorModule::BasketClaimRowDustCapTao` and returns its
/// length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::BasketClaimRowDustCapTao`.
pub fn decode(input: &[u8]) -> Result<u64, DecodeError> {
    fixed::complete(input, fixed::scalar::<u64>)
}
