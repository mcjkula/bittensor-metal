//! The storage entry `SubtensorModule::AlphaV2MapLastKey`.

use scale::output::EncodeError;

use crate::sequence::output::{self, DecodedSequence, SequenceError};

/// Decodes the complete result of `SubtensorModule::AlphaV2MapLastKey`.
pub fn decode(encoded: &[u8]) -> Result<Option<DecodedSequence<'_>>, SequenceError> {
    output::decode_optional_bytes(encoded)
}
/// The key of the storage entry `SubtensorModule::AlphaV2MapLastKey`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0x6D, 0x89, 0x24, 0xB2, 0x74, 0x3A, 0xCC, 0x37, 0x06, 0xD5, 0x9B, 0x9E, 0x10, 0x6A, 0x12, 0x2A,
];

/// Writes the storage key of `SubtensorModule::AlphaV2MapLastKey` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
