//! The storage entry `SubtensorModule::MaxMechanismCount`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::subtensor_runtime_common::mech_id::MechId;

/// The key of the storage entry `SubtensorModule::MaxMechanismCount`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0x5D, 0xC7, 0xE6, 0x6B, 0x35, 0x5D, 0x6D, 0x40, 0x42, 0xCB, 0x21, 0x56, 0x68, 0x84, 0x09, 0x4C,
];

/// Writes the storage key of `SubtensorModule::MaxMechanismCount` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::MaxMechanismCount`.
pub fn decode(input: &[u8]) -> Result<MechId, DecodeError> {
    fixed::complete(input, MechId::decode)
}
