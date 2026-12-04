//! The storage entry `Crowdloan::NextCrowdloanId`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `Crowdloan::NextCrowdloanId`.
pub const KEY: [u8; 32] = [
    0x3D, 0x9C, 0xAD, 0x2B, 0xAF, 0x70, 0x2E, 0x20, 0xB1, 0x36, 0xF4, 0xC8, 0x90, 0x0C, 0xD8, 0x02,
    0x61, 0xD5, 0xAA, 0x74, 0x8B, 0xA0, 0x47, 0x4D, 0x9C, 0x1F, 0x5C, 0xEC, 0x64, 0xE0, 0xE4, 0x99,
];

/// Writes the storage key of `Crowdloan::NextCrowdloanId` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `Crowdloan::NextCrowdloanId`.
pub fn decode(input: &[u8]) -> Result<u32, DecodeError> {
    fixed::complete(input, fixed::scalar::<u32>)
}
