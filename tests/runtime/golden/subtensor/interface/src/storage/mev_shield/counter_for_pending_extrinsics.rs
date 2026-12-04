//! The storage entry `MevShield::CounterForPendingExtrinsics`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `MevShield::CounterForPendingExtrinsics`.
pub const KEY: [u8; 32] = [
    0x9E, 0x94, 0xFC, 0x9E, 0xCF, 0x3C, 0x8D, 0x51, 0xC7, 0xBA, 0xBA, 0x39, 0x08, 0x0F, 0xB4, 0x33,
    0x81, 0x73, 0xBB, 0xA2, 0xDF, 0xA2, 0x93, 0x82, 0x52, 0x91, 0x13, 0x6A, 0xB4, 0x7D, 0x73, 0x65,
];

/// Writes the storage key of `MevShield::CounterForPendingExtrinsics` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `MevShield::CounterForPendingExtrinsics`.
pub fn decode(input: &[u8]) -> Result<u32, DecodeError> {
    fixed::complete(input, fixed::scalar::<u32>)
}
