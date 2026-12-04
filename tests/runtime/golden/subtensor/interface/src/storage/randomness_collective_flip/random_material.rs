//! The storage entry `RandomnessCollectiveFlip::RandomMaterial`.

use metadata::registry::TypeId;
use scale::output::EncodeError;

use crate::sequence::output::{self, DecodedSequence, SequenceError};
use crate::wire_registry;

/// Decodes the complete result of `RandomnessCollectiveFlip::RandomMaterial`.
pub fn decode(encoded: &[u8]) -> Result<DecodedSequence<'_>, SequenceError> {
    output::decode(encoded, &wire_registry::REGISTRY, TypeId::new(438), None)
}
/// The key of the storage entry `RandomnessCollectiveFlip::RandomMaterial`.
pub const KEY: [u8; 32] = [
    0xBD, 0x2A, 0x52, 0x93, 0x79, 0x47, 0x50, 0x88, 0xD3, 0xE2, 0x9A, 0x91, 0x8C, 0xD4, 0x78, 0x72,
    0x1A, 0x39, 0xEC, 0x76, 0x7B, 0xD5, 0x26, 0x91, 0x11, 0xE6, 0x49, 0x2A, 0x16, 0x75, 0x70, 0x2A,
];

/// Writes the storage key of `RandomnessCollectiveFlip::RandomMaterial` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
