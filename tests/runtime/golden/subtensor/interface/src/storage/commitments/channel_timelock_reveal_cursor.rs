//! The storage entry `Commitments::ChannelTimelockRevealCursor`.

use scale::output::EncodeError;

use crate::sequence::output::{self, DecodedSequence, SequenceError};

/// Decodes the complete result of `Commitments::ChannelTimelockRevealCursor`.
pub fn decode(encoded: &[u8]) -> Result<DecodedSequence<'_>, SequenceError> {
    output::decode_bytes(encoded)
}
/// The key of the storage entry `Commitments::ChannelTimelockRevealCursor`.
pub const KEY: [u8; 32] = [
    0xCA, 0x40, 0x72, 0x06, 0xEC, 0x1A, 0xB7, 0x26, 0xB2, 0x63, 0x6C, 0x4B, 0x14, 0x5A, 0xC2, 0x87,
    0xF2, 0x8D, 0x18, 0x4C, 0x7F, 0x69, 0xFF, 0x8A, 0x33, 0xC6, 0x4F, 0x9B, 0x08, 0x32, 0x87, 0xCA,
];

/// Writes the storage key of `Commitments::ChannelTimelockRevealCursor` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
