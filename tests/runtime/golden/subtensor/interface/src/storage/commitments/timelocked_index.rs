//! The storage entry `Commitments::TimelockedIndex`.

use metadata::registry::TypeId;
use scale::output::EncodeError;

use crate::sequence::output::{self, DecodedSequence, SequenceError};
use crate::wire_registry;

/// Decodes the complete result of `Commitments::TimelockedIndex`.
pub fn decode(encoded: &[u8]) -> Result<DecodedSequence<'_>, SequenceError> {
    output::decode(encoded, &wire_registry::REGISTRY, TypeId::new(588), None)
}
/// The key of the storage entry `Commitments::TimelockedIndex`.
pub const KEY: [u8; 32] = [
    0xCA, 0x40, 0x72, 0x06, 0xEC, 0x1A, 0xB7, 0x26, 0xB2, 0x63, 0x6C, 0x4B, 0x14, 0x5A, 0xC2, 0x87,
    0xB8, 0x98, 0x91, 0xF7, 0x70, 0x1C, 0x74, 0x22, 0x0A, 0x38, 0xFB, 0xC5, 0xC6, 0xB2, 0xF5, 0x48,
];

/// Writes the storage key of `Commitments::TimelockedIndex` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
