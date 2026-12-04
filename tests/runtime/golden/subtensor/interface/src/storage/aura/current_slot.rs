//! The storage entry `Aura::CurrentSlot`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::sp_consensus_slots::slot::Slot;

/// The key of the storage entry `Aura::CurrentSlot`.
pub const KEY: [u8; 32] = [
    0x57, 0xF8, 0xDC, 0x2F, 0x5A, 0xB0, 0x94, 0x67, 0x89, 0x6F, 0x47, 0x30, 0x0F, 0x04, 0x24, 0x38,
    0x06, 0x15, 0x5B, 0x3C, 0xD9, 0xA8, 0xC9, 0xE5, 0xE9, 0xA2, 0x3F, 0xD5, 0xDC, 0x13, 0xA5, 0xED,
];

/// Writes the storage key of `Aura::CurrentSlot` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `Aura::CurrentSlot`.
pub fn decode(input: &[u8]) -> Result<Slot, DecodeError> {
    fixed::complete(input, Slot::decode)
}
