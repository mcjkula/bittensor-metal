//! The storage entry `Grandpa::Authorities`.

use metadata::registry::TypeId;
use scale::output::EncodeError;

use crate::sequence::output::{self, DecodedSequence, SequenceError};
use crate::wire_registry;

/// Decodes the complete result of `Grandpa::Authorities`.
pub fn decode(encoded: &[u8]) -> Result<DecodedSequence<'_>, SequenceError> {
    output::decode(encoded, &wire_registry::REGISTRY, TypeId::new(442), None)
}
/// The key of the storage entry `Grandpa::Authorities`.
pub const KEY: [u8; 32] = [
    0x5F, 0x9C, 0xC4, 0x5B, 0x7A, 0x00, 0xC5, 0x89, 0x93, 0x61, 0xE1, 0xC6, 0x09, 0x96, 0x78, 0xDC,
    0x5E, 0x06, 0x21, 0xC4, 0x86, 0x9A, 0xA6, 0x0C, 0x02, 0xBE, 0x9A, 0xDC, 0xC9, 0x8A, 0x0D, 0x1D,
];

/// Writes the storage key of `Grandpa::Authorities` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
