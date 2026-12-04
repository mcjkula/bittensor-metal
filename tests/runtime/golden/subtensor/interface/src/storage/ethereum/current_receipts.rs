//! The storage entry `Ethereum::CurrentReceipts`.

use metadata::registry::TypeId;
use scale::output::EncodeError;

use crate::sequence::output::{self, DecodedSequence, SequenceError};
use crate::wire_registry;

/// Decodes the complete result of `Ethereum::CurrentReceipts`.
pub fn decode(encoded: &[u8]) -> Result<DecodedSequence<'_>, SequenceError> {
    output::decode(encoded, &wire_registry::REGISTRY, TypeId::new(617), None)
}
/// The key of the storage entry `Ethereum::CurrentReceipts`.
pub const KEY: [u8; 32] = [
    0x20, 0x13, 0x75, 0x4D, 0xD0, 0x03, 0x84, 0x0A, 0xEA, 0x66, 0xB3, 0x49, 0xF8, 0x24, 0x1E, 0x25,
    0xB1, 0xEF, 0x0B, 0x10, 0x89, 0x28, 0xF2, 0xA3, 0xC1, 0x49, 0x72, 0x8B, 0xBD, 0x19, 0xFB, 0x48,
];

/// Writes the storage key of `Ethereum::CurrentReceipts` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
