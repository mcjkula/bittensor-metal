//! The storage entry `MevShield::MaxPendingExtrinsicsLimit`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `MevShield::MaxPendingExtrinsicsLimit`.
pub const KEY: [u8; 32] = [
    0x9E, 0x94, 0xFC, 0x9E, 0xCF, 0x3C, 0x8D, 0x51, 0xC7, 0xBA, 0xBA, 0x39, 0x08, 0x0F, 0xB4, 0x33,
    0xB2, 0xB7, 0xAB, 0xDF, 0x83, 0xB4, 0x17, 0xD9, 0x57, 0x9E, 0xC7, 0x49, 0xBF, 0x5C, 0xA6, 0x65,
];

/// Writes the storage key of `MevShield::MaxPendingExtrinsicsLimit` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `MevShield::MaxPendingExtrinsicsLimit`.
pub fn decode(input: &[u8]) -> Result<u32, DecodeError> {
    fixed::complete(input, fixed::scalar::<u32>)
}
