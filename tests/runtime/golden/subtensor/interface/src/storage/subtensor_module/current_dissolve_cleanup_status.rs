//! The storage entry `SubtensorModule::CurrentDissolveCleanupStatus`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_subtensor::subnets::dissolution::dissolve_cleanup_status::DissolveCleanupStatus;

/// Decodes the complete SCALE result of `SubtensorModule::CurrentDissolveCleanupStatus`.
pub fn decode(input: &[u8]) -> Result<DissolveCleanupStatus<'_>, DecodeError> {
    fixed::complete(input, DissolveCleanupStatus::read)
}
/// The key of the storage entry `SubtensorModule::CurrentDissolveCleanupStatus`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0x45, 0x31, 0x44, 0x1A, 0xE7, 0x61, 0xF5, 0xC6, 0x83, 0x42, 0x32, 0x98, 0xB9, 0x5C, 0x35, 0x14,
];

/// Writes the storage key of `SubtensorModule::CurrentDissolveCleanupStatus` and returns its
/// length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
