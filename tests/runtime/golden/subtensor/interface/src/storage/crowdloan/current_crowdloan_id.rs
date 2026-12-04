//! The storage entry `Crowdloan::CurrentCrowdloanId`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `Crowdloan::CurrentCrowdloanId`.
pub const KEY: [u8; 32] = [
    0x3D, 0x9C, 0xAD, 0x2B, 0xAF, 0x70, 0x2E, 0x20, 0xB1, 0x36, 0xF4, 0xC8, 0x90, 0x0C, 0xD8, 0x02,
    0x5D, 0x6D, 0x50, 0xE9, 0x1E, 0x6F, 0xD9, 0xE0, 0x85, 0x6B, 0x65, 0xC3, 0xB6, 0xEA, 0x7C, 0x22,
];

/// Writes the storage key of `Crowdloan::CurrentCrowdloanId` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `Crowdloan::CurrentCrowdloanId`.
pub fn decode(input: &[u8]) -> Result<u32, DecodeError> {
    fixed::complete(input, fixed::scalar::<u32>)
}
