//! The storage entry `TransactionPayment::NextFeeMultiplier`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::sp_arithmetic::fixed_point::fixed_u128::FixedU128;

/// The key of the storage entry `TransactionPayment::NextFeeMultiplier`.
pub const KEY: [u8; 32] = [
    0x3F, 0x14, 0x67, 0xA0, 0x96, 0xBC, 0xD7, 0x1A, 0x5B, 0x6A, 0x0C, 0x81, 0x55, 0xE2, 0x08, 0x10,
    0x3F, 0x2E, 0xDF, 0x3B, 0xDF, 0x38, 0x1D, 0xEB, 0xE3, 0x31, 0xAB, 0x74, 0x46, 0xAD, 0xDF, 0xDC,
];

/// Writes the storage key of `TransactionPayment::NextFeeMultiplier` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `TransactionPayment::NextFeeMultiplier`.
pub fn decode(input: &[u8]) -> Result<FixedU128, DecodeError> {
    fixed::complete(input, FixedU128::decode)
}
