//! The storage entry `System::ParentHash`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::primitive_types::h256;

/// The key of the storage entry `System::ParentHash`.
pub const KEY: [u8; 32] = [
    0x26, 0xAA, 0x39, 0x4E, 0xEA, 0x56, 0x30, 0xE0, 0x7C, 0x48, 0xAE, 0x0C, 0x95, 0x58, 0xCE, 0xF7,
    0x8A, 0x42, 0xF3, 0x33, 0x23, 0xCB, 0x5C, 0xED, 0x3B, 0x44, 0xDD, 0x82, 0x5F, 0xDA, 0x9F, 0xCC,
];

/// Writes the storage key of `System::ParentHash` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `System::ParentHash`.
pub fn decode(input: &[u8]) -> Result<h256::H256, DecodeError> {
    fixed::complete(input, h256::H256::decode)
}
