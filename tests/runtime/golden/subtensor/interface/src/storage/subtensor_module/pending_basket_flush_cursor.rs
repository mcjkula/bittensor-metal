//! The storage entry `SubtensorModule::PendingBasketFlushCursor`.

use scale::output::EncodeError;

use crate::sequence::output::{self, DecodedSequence, SequenceError};

/// Decodes the complete result of `SubtensorModule::PendingBasketFlushCursor`.
pub fn decode(encoded: &[u8]) -> Result<DecodedSequence<'_>, SequenceError> {
    output::decode_bytes(encoded)
}
/// The key of the storage entry `SubtensorModule::PendingBasketFlushCursor`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0xBF, 0x68, 0xE2, 0x74, 0x13, 0xEE, 0xD9, 0xD2, 0xEE, 0x39, 0x73, 0xC7, 0x9C, 0xA3, 0x79, 0x0E,
];

/// Writes the storage key of `SubtensorModule::PendingBasketFlushCursor` and returns its
/// length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
