//! The storage entry `BaseFee::Elasticity`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::sp_arithmetic::per_things::permill::Permill;

/// The key of the storage entry `BaseFee::Elasticity`.
pub const KEY: [u8; 32] = [
    0xC1, 0xFE, 0xF3, 0xB7, 0x20, 0x7C, 0x11, 0xA5, 0x2D, 0xF1, 0x3C, 0x12, 0x88, 0x4E, 0x77, 0x26,
    0x09, 0xBC, 0x3A, 0x1E, 0x53, 0x2C, 0x9C, 0xB8, 0x5D, 0x57, 0xFE, 0xED, 0x02, 0xCB, 0xFF, 0x8E,
];

/// Writes the storage key of `BaseFee::Elasticity` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `BaseFee::Elasticity`.
pub fn decode(input: &[u8]) -> Result<Permill, DecodeError> {
    fixed::complete(input, Permill::decode)
}
