//! The storage entry `TransactionPayment::StorageVersion`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_transaction_payment::releases::Releases;

/// Decodes the entire SCALE encoding of the `TransactionPayment::StorageVersion` stored value.
pub fn decode(encoded: &[u8]) -> Result<Releases, DecodeError> {
    fixed::complete(encoded, Releases::read)
}
/// The key of the storage entry `TransactionPayment::StorageVersion`.
pub const KEY: [u8; 32] = [
    0x3F, 0x14, 0x67, 0xA0, 0x96, 0xBC, 0xD7, 0x1A, 0x5B, 0x6A, 0x0C, 0x81, 0x55, 0xE2, 0x08, 0x10,
    0x30, 0x8C, 0xE9, 0x61, 0x5D, 0xE0, 0x77, 0x5A, 0x82, 0xF8, 0xA9, 0x4D, 0xC3, 0xD2, 0x85, 0xA1,
];

/// Writes the storage key of `TransactionPayment::StorageVersion` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
