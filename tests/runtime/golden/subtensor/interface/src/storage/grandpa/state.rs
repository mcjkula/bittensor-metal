//! The storage entry `Grandpa::State`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_grandpa::stored::Stored;

/// Decodes all of the SCALE result of `Grandpa::State`.
pub fn decode(input: &[u8]) -> Result<Stored, DecodeError> {
    fixed::complete(input, Stored::read)
}
/// The key of the storage entry `Grandpa::State`.
pub const KEY: [u8; 32] = [
    0x5F, 0x9C, 0xC4, 0x5B, 0x7A, 0x00, 0xC5, 0x89, 0x93, 0x61, 0xE1, 0xC6, 0x09, 0x96, 0x78, 0xDC,
    0xF3, 0x9A, 0x10, 0x7F, 0x2D, 0x8D, 0x38, 0x54, 0xC9, 0xAB, 0xA9, 0xB0, 0x21, 0xF4, 0x3D, 0x9C,
];

/// Writes the storage key of `Grandpa::State` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
