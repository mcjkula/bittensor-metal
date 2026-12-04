//! The storage entry `Contracts::DeletionQueueCounter`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_contracts::storage::deletion_queue::DeletionQueue;

/// The key of the storage entry `Contracts::DeletionQueueCounter`.
pub const KEY: [u8; 32] = [
    0x43, 0x42, 0x19, 0x3E, 0x49, 0x6F, 0xAB, 0x7E, 0xC5, 0x9D, 0x61, 0x5E, 0xD0, 0xDC, 0x55, 0x30,
    0x6C, 0xFF, 0xD4, 0x73, 0xB8, 0x28, 0xDD, 0x9D, 0x09, 0x12, 0xB3, 0x7C, 0xB2, 0x33, 0x9E, 0x79,
];

/// Writes the storage key of `Contracts::DeletionQueueCounter` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `Contracts::DeletionQueueCounter`.
pub fn decode(input: &[u8]) -> Result<DeletionQueue, DecodeError> {
    fixed::complete(input, DeletionQueue::decode)
}
