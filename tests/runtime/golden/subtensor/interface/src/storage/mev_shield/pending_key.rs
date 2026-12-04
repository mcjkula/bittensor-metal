//! The storage entry `MevShield::PendingKey`.

use scale::output::EncodeError;

use crate::sequence::output::{self, DecodedSequence, SequenceError};

/// Decodes the complete result of `MevShield::PendingKey`.
pub fn decode(encoded: &[u8]) -> Result<DecodedSequence<'_>, SequenceError> {
    output::decode_bytes(encoded)
}
/// The key of the storage entry `MevShield::PendingKey`.
pub const KEY: [u8; 32] = [
    0x9E, 0x94, 0xFC, 0x9E, 0xCF, 0x3C, 0x8D, 0x51, 0xC7, 0xBA, 0xBA, 0x39, 0x08, 0x0F, 0xB4, 0x33,
    0x2E, 0x93, 0x6F, 0x68, 0xCC, 0xC2, 0x70, 0xA1, 0x15, 0x5B, 0x59, 0x39, 0x70, 0x41, 0x9E, 0xDD,
];

/// Writes the storage key of `MevShield::PendingKey` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
