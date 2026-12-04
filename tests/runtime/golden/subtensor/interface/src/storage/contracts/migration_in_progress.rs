//! The storage entry `Contracts::MigrationInProgress`.

use scale::output::EncodeError;

use crate::sequence::output::{self, DecodedSequence, SequenceError};

/// Decodes the complete result of `Contracts::MigrationInProgress`.
pub fn decode(encoded: &[u8]) -> Result<DecodedSequence<'_>, SequenceError> {
    output::decode_bytes(encoded)
}
/// The key of the storage entry `Contracts::MigrationInProgress`.
pub const KEY: [u8; 32] = [
    0x43, 0x42, 0x19, 0x3E, 0x49, 0x6F, 0xAB, 0x7E, 0xC5, 0x9D, 0x61, 0x5E, 0xD0, 0xDC, 0x55, 0x30,
    0x1A, 0xCF, 0x9E, 0x4B, 0x18, 0xCF, 0x3F, 0x07, 0x46, 0x72, 0x43, 0x43, 0x91, 0x0A, 0xD7, 0x24,
];

/// Writes the storage key of `Contracts::MigrationInProgress` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
