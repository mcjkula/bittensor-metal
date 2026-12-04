//! The storage entry `SubtensorModule::BetaIndexSnapshot`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_subtensor::pallet::beta_index_snapshot_of::BetaIndexSnapshotOf;

/// The key of the storage entry `SubtensorModule::BetaIndexSnapshot`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0x89, 0x62, 0x55, 0x6B, 0x63, 0x28, 0xC9, 0xFF, 0x4B, 0x98, 0xE3, 0x39, 0x09, 0x6C, 0x5C, 0xB9,
];

/// Writes the storage key of `SubtensorModule::BetaIndexSnapshot` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::BetaIndexSnapshot`.
pub fn decode(input: &[u8]) -> Result<BetaIndexSnapshotOf, DecodeError> {
    fixed::complete(input, BetaIndexSnapshotOf::decode)
}
