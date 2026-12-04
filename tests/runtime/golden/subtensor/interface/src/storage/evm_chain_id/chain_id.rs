//! The storage entry `EVMChainId::ChainId`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `EVMChainId::ChainId`.
pub const KEY: [u8; 32] = [
    0x0F, 0x63, 0x42, 0xBE, 0x23, 0x14, 0x8B, 0x1F, 0xEC, 0xB2, 0x83, 0x22, 0xDC, 0xB3, 0x0A, 0xEF,
    0xD8, 0xB4, 0x51, 0x9D, 0x4A, 0xCE, 0xB8, 0x07, 0x3D, 0xBA, 0xFF, 0xDE, 0x1E, 0xEF, 0x0D, 0x79,
];

/// Writes the storage key of `EVMChainId::ChainId` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `EVMChainId::ChainId`.
pub fn decode(input: &[u8]) -> Result<u64, DecodeError> {
    fixed::complete(input, fixed::scalar::<u64>)
}
