//! The storage entry `Drand::BeaconConfig`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_drand::beacon_configuration::BeaconConfiguration;

/// Decodes the complete SCALE result of `Drand::BeaconConfig`.
pub fn decode(input: &[u8]) -> Result<BeaconConfiguration<'_>, DecodeError> {
    fixed::complete(input, BeaconConfiguration::read)
}
/// The key of the storage entry `Drand::BeaconConfig`.
pub const KEY: [u8; 32] = [
    0xA2, 0x85, 0xCD, 0xB6, 0x6E, 0x8B, 0x85, 0x24, 0xEA, 0x70, 0xB1, 0x69, 0x3C, 0x7B, 0x1E, 0x05,
    0x08, 0x19, 0x4C, 0xD5, 0xE8, 0x31, 0x70, 0xF4, 0xEB, 0x38, 0x04, 0x3B, 0x57, 0x70, 0xAA, 0x61,
];

/// Writes the storage key of `Drand::BeaconConfig` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
