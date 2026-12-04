//! The storage entry `Aura::Authorities`.

use metadata::registry::TypeId;
use scale::output::EncodeError;

use crate::sequence::output::{self, DecodedSequence, SequenceError};
use crate::wire_registry;

/// Decodes the complete result of `Aura::Authorities`.
pub fn decode(encoded: &[u8]) -> Result<DecodedSequence<'_>, SequenceError> {
    output::decode(encoded, &wire_registry::REGISTRY, TypeId::new(330), None)
}
/// The key of the storage entry `Aura::Authorities`.
pub const KEY: [u8; 32] = [
    0x57, 0xF8, 0xDC, 0x2F, 0x5A, 0xB0, 0x94, 0x67, 0x89, 0x6F, 0x47, 0x30, 0x0F, 0x04, 0x24, 0x38,
    0x5E, 0x06, 0x21, 0xC4, 0x86, 0x9A, 0xA6, 0x0C, 0x02, 0xBE, 0x9A, 0xDC, 0xC9, 0x8A, 0x0D, 0x1D,
];

/// Writes the storage key of `Aura::Authorities` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
