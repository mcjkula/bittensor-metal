//! The storage entry `Ethereum::CurrentTransactionStatuses`.

use metadata::registry::TypeId;
use scale::output::EncodeError;

use crate::sequence::output::{self, DecodedSequence, SequenceError};
use crate::wire_registry;

/// Decodes the complete result of `Ethereum::CurrentTransactionStatuses`.
pub fn decode(encoded: &[u8]) -> Result<DecodedSequence<'_>, SequenceError> {
    output::decode(encoded, &wire_registry::REGISTRY, TypeId::new(618), None)
}
/// The key of the storage entry `Ethereum::CurrentTransactionStatuses`.
pub const KEY: [u8; 32] = [
    0x20, 0x13, 0x75, 0x4D, 0xD0, 0x03, 0x84, 0x0A, 0xEA, 0x66, 0xB3, 0x49, 0xF8, 0x24, 0x1E, 0x25,
    0x82, 0xFB, 0xCE, 0x23, 0x62, 0x36, 0xC6, 0x3B, 0x34, 0x35, 0x10, 0x52, 0xF9, 0x6F, 0x67, 0x51,
];

/// Writes the storage key of `Ethereum::CurrentTransactionStatuses` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
