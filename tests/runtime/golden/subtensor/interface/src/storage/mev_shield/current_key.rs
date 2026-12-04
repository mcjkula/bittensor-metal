//! The storage entry `MevShield::CurrentKey`.

use scale::output::EncodeError;

use crate::sequence::output::{self, DecodedSequence, SequenceError};

/// Decodes the complete result of `MevShield::CurrentKey`.
pub fn decode(encoded: &[u8]) -> Result<DecodedSequence<'_>, SequenceError> {
    output::decode_bytes(encoded)
}
/// The key of the storage entry `MevShield::CurrentKey`.
pub const KEY: [u8; 32] = [
    0x9E, 0x94, 0xFC, 0x9E, 0xCF, 0x3C, 0x8D, 0x51, 0xC7, 0xBA, 0xBA, 0x39, 0x08, 0x0F, 0xB4, 0x33,
    0x33, 0x2A, 0x42, 0xE8, 0x31, 0xA6, 0x79, 0xAA, 0x4C, 0x1B, 0x63, 0xB8, 0x0F, 0x5E, 0xF4, 0x77,
];

/// Writes the storage key of `MevShield::CurrentKey` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
