//! The storage entry `LimitOrders::LimitOrdersEnabled`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The key of the storage entry `LimitOrders::LimitOrdersEnabled`.
pub const KEY: [u8; 32] = [
    0x48, 0x99, 0x46, 0xC8, 0xCE, 0x27, 0x52, 0xC0, 0xEB, 0xCE, 0x53, 0xF1, 0x67, 0xF6, 0xEF, 0x2E,
    0xE7, 0x4C, 0xE0, 0xF7, 0xAD, 0x1C, 0xF0, 0xA3, 0x42, 0xA5, 0xF0, 0xF1, 0x44, 0x2A, 0xDA, 0xDA,
];

/// Writes the storage key of `LimitOrders::LimitOrdersEnabled` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `LimitOrders::LimitOrdersEnabled`.
pub fn decode(input: &[u8]) -> Result<u8, DecodeError> {
    fixed::complete(input, fixed::boolean)
}
