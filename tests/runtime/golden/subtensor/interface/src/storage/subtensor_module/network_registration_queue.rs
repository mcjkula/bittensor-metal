//! The storage entry `SubtensorModule::NetworkRegistrationQueue`.

use metadata::registry::TypeId;
use scale::output::EncodeError;

use crate::sequence::output::{self, DecodedSequence, SequenceError};
use crate::wire_registry;

/// Decodes the complete result of `SubtensorModule::NetworkRegistrationQueue`.
pub fn decode(encoded: &[u8]) -> Result<DecodedSequence<'_>, SequenceError> {
    output::decode(encoded, &wire_registry::REGISTRY, TypeId::new(494), None)
}
/// The key of the storage entry `SubtensorModule::NetworkRegistrationQueue`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0x73, 0x17, 0xBF, 0xA2, 0xE1, 0xD0, 0x79, 0x76, 0xBF, 0x90, 0xEE, 0x45, 0x7A, 0xB9, 0x2D, 0x9C,
];

/// Writes the storage key of `SubtensorModule::NetworkRegistrationQueue` and returns its
/// length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
