//! The storage entry `Ethereum::CounterForPending`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `Ethereum::CounterForPending`.
pub const KEY: [u8; 32] = [
    0x20, 0x13, 0x75, 0x4D, 0xD0, 0x03, 0x84, 0x0A, 0xEA, 0x66, 0xB3, 0x49, 0xF8, 0x24, 0x1E, 0x25,
    0xB6, 0xC6, 0x18, 0x46, 0xD8, 0x7D, 0x45, 0x5A, 0x92, 0xDE, 0x07, 0xF4, 0xCE, 0x34, 0xC1, 0x60,
];

/// Writes the storage key of `Ethereum::CounterForPending` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `Ethereum::CounterForPending`.
pub fn decode(input: &[u8]) -> Result<u32, DecodeError> {
    fixed::complete(input, fixed::scalar::<u32>)
}
