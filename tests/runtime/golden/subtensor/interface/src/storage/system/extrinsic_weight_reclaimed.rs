//! The storage entry `System::ExtrinsicWeightReclaimed`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::sp_weights::weight_v2::weight::Weight;

/// Decodes all the bytes of `System::ExtrinsicWeightReclaimed`.
pub fn decode(encoded: &[u8]) -> Result<Weight, DecodeError> {
    fixed::complete(encoded, Weight::read)
}
/// The key of the storage entry `System::ExtrinsicWeightReclaimed`.
pub const KEY: [u8; 32] = [
    0x26, 0xAA, 0x39, 0x4E, 0xEA, 0x56, 0x30, 0xE0, 0x7C, 0x48, 0xAE, 0x0C, 0x95, 0x58, 0xCE, 0xF7,
    0x0C, 0xCF, 0x05, 0x57, 0x43, 0x73, 0x8B, 0x7A, 0x91, 0xA6, 0xFB, 0x88, 0xEC, 0xE3, 0x3C, 0xAC,
];

/// Writes the storage key of `System::ExtrinsicWeightReclaimed` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
