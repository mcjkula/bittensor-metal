//! The storage entry `MevShield::ExtrinsicLifetime`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `MevShield::ExtrinsicLifetime`.
pub const KEY: [u8; 32] = [
    0x9E, 0x94, 0xFC, 0x9E, 0xCF, 0x3C, 0x8D, 0x51, 0xC7, 0xBA, 0xBA, 0x39, 0x08, 0x0F, 0xB4, 0x33,
    0xFD, 0x1A, 0x08, 0x21, 0xCF, 0xA2, 0x61, 0xF7, 0x80, 0x96, 0xDF, 0xEB, 0xC2, 0x2E, 0x24, 0x48,
];

/// Writes the storage key of `MevShield::ExtrinsicLifetime` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `MevShield::ExtrinsicLifetime`.
pub fn decode(input: &[u8]) -> Result<u32, DecodeError> {
    fixed::complete(input, fixed::scalar::<u32>)
}
