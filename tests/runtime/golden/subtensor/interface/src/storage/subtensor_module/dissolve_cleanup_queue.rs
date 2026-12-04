//! The storage entry `SubtensorModule::DissolveCleanupQueue`.

use metadata::registry::TypeId;
use scale::output::EncodeError;

use crate::sequence::output::{self, DecodedSequence, SequenceError};
use crate::wire_registry;

/// Decodes the complete result of `SubtensorModule::DissolveCleanupQueue`.
pub fn decode(encoded: &[u8]) -> Result<DecodedSequence<'_>, SequenceError> {
    output::decode(encoded, &wire_registry::REGISTRY, TypeId::new(182), None)
}
/// The key of the storage entry `SubtensorModule::DissolveCleanupQueue`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0x1B, 0x3F, 0x4F, 0xB9, 0x30, 0x9F, 0x90, 0xF6, 0xE2, 0x6D, 0x57, 0x67, 0xA2, 0x11, 0x8E, 0xCA,
];

/// Writes the storage key of `SubtensorModule::DissolveCleanupQueue` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
