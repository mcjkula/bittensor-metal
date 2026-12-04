//! The storage entry `Ethereum::CurrentBlock`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::ethereum::block::Block;

/// Decodes the complete SCALE result of `Ethereum::CurrentBlock`.
pub fn decode(input: &[u8]) -> Result<Block<'_>, DecodeError> {
    fixed::complete(input, Block::read)
}
/// The key of the storage entry `Ethereum::CurrentBlock`.
pub const KEY: [u8; 32] = [
    0x20, 0x13, 0x75, 0x4D, 0xD0, 0x03, 0x84, 0x0A, 0xEA, 0x66, 0xB3, 0x49, 0xF8, 0x24, 0x1E, 0x25,
    0xC8, 0xC1, 0x56, 0xF8, 0x16, 0x4E, 0x04, 0x65, 0xC7, 0x4B, 0x89, 0x72, 0xEA, 0x68, 0xB4, 0xB3,
];

/// Writes the storage key of `Ethereum::CurrentBlock` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
