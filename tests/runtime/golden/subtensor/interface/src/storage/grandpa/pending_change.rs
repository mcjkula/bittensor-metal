//! The storage entry `Grandpa::PendingChange`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_grandpa::stored_pending_change::StoredPendingChange;

/// Decodes the complete SCALE result of `Grandpa::PendingChange`.
pub fn decode(input: &[u8]) -> Result<StoredPendingChange<'_>, DecodeError> {
    fixed::complete(input, StoredPendingChange::read)
}
/// The key of the storage entry `Grandpa::PendingChange`.
pub const KEY: [u8; 32] = [
    0x5F, 0x9C, 0xC4, 0x5B, 0x7A, 0x00, 0xC5, 0x89, 0x93, 0x61, 0xE1, 0xC6, 0x09, 0x96, 0x78, 0xDC,
    0x2F, 0xF6, 0x59, 0x91, 0xB1, 0xC9, 0x15, 0xDD, 0x6C, 0xC8, 0xD4, 0x82, 0x5E, 0xAC, 0xFC, 0xB4,
];

/// Writes the storage key of `Grandpa::PendingChange` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
