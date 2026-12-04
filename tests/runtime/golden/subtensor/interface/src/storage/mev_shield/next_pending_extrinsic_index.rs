//! The storage entry `MevShield::NextPendingExtrinsicIndex`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `MevShield::NextPendingExtrinsicIndex`.
pub const KEY: [u8; 32] = [
    0x9E, 0x94, 0xFC, 0x9E, 0xCF, 0x3C, 0x8D, 0x51, 0xC7, 0xBA, 0xBA, 0x39, 0x08, 0x0F, 0xB4, 0x33,
    0x54, 0xBC, 0x2E, 0x79, 0x46, 0xCE, 0x56, 0xB7, 0x68, 0xBB, 0x6F, 0x70, 0x78, 0xF7, 0x2E, 0xE7,
];

/// Writes the storage key of `MevShield::NextPendingExtrinsicIndex` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `MevShield::NextPendingExtrinsicIndex`.
pub fn decode(input: &[u8]) -> Result<u32, DecodeError> {
    fixed::complete(input, fixed::scalar::<u32>)
}
