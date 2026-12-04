//! The storage entry `System::Digest`.

use scale::output::EncodeError;

use crate::sequence::output::item::sp_runtime_generic_digest_digest_item;
use crate::sequence::output::{self, DecodedSequence, SequenceError};

/// Decodes the complete result of `System::Digest`.
pub fn decode(encoded: &[u8]) -> Result<DecodedSequence<'_>, SequenceError> {
    output::decode_variants(encoded, |input| {
        sp_runtime_generic_digest_digest_item::read(input).map(|(_, rest)| rest)
    })
}
/// The key of the storage entry `System::Digest`.
pub const KEY: [u8; 32] = [
    0x26, 0xAA, 0x39, 0x4E, 0xEA, 0x56, 0x30, 0xE0, 0x7C, 0x48, 0xAE, 0x0C, 0x95, 0x58, 0xCE, 0xF7,
    0x99, 0xE7, 0xF9, 0x3F, 0xC6, 0xA9, 0x8F, 0x08, 0x74, 0xFD, 0x05, 0x7F, 0x11, 0x1C, 0x4D, 0x2D,
];

/// Writes the storage key of `System::Digest` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
