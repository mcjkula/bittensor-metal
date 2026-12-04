//! The storage entry `EVM::WhitelistedCreators`.

use metadata::registry::TypeId;
use scale::output::EncodeError;

use crate::sequence::output::{self, DecodedSequence, SequenceError};
use crate::wire_registry;

/// Decodes the complete result of `EVM::WhitelistedCreators`.
pub fn decode(encoded: &[u8]) -> Result<DecodedSequence<'_>, SequenceError> {
    output::decode(encoded, &wire_registry::REGISTRY, TypeId::new(362), None)
}
/// The key of the storage entry `EVM::WhitelistedCreators`.
pub const KEY: [u8; 32] = [
    0x1D, 0xA5, 0x3B, 0x77, 0x5B, 0x27, 0x04, 0x00, 0xE7, 0xE6, 0x1E, 0xD5, 0xCB, 0xC5, 0xA1, 0x46,
    0x5B, 0x92, 0xF6, 0x21, 0xAA, 0xEE, 0x5A, 0x6C, 0x22, 0x51, 0xBE, 0xDE, 0x7B, 0x17, 0xAE, 0xFB,
];

/// Writes the storage key of `EVM::WhitelistedCreators` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
