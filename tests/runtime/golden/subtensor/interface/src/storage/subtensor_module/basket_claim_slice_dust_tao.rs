//! The storage entry `SubtensorModule::BasketClaimSliceDustTao`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `SubtensorModule::BasketClaimSliceDustTao`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0x17, 0xD4, 0xD3, 0xDD, 0x7E, 0x23, 0x55, 0xF4, 0x09, 0xFF, 0xEB, 0xD6, 0xFC, 0x57, 0xAF, 0xF6,
];

/// Writes the storage key of `SubtensorModule::BasketClaimSliceDustTao` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::BasketClaimSliceDustTao`.
pub fn decode(input: &[u8]) -> Result<u64, DecodeError> {
    fixed::complete(input, fixed::scalar::<u64>)
}
