//! The storage entry `SubtensorModule::BetaIndexSweep`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_subtensor::pallet::beta_index_sweep_of::BetaIndexSweepOf;

/// Decodes the complete SCALE result of `SubtensorModule::BetaIndexSweep`.
pub fn decode(input: &[u8]) -> Result<BetaIndexSweepOf<'_>, DecodeError> {
    fixed::complete(input, BetaIndexSweepOf::read)
}
/// The key of the storage entry `SubtensorModule::BetaIndexSweep`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0xA2, 0xAD, 0x9A, 0x99, 0xFE, 0x06, 0xB1, 0xC9, 0xA0, 0x85, 0x5C, 0xF8, 0x8F, 0xB8, 0xD7, 0x6E,
];

/// Writes the storage key of `SubtensorModule::BetaIndexSweep` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
