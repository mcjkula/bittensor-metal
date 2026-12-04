//! The storage entry `Balances::InactiveIssuance`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The key of the storage entry `Balances::InactiveIssuance`.
pub const KEY: [u8; 32] = [
    0xC2, 0x26, 0x12, 0x76, 0xCC, 0x9D, 0x1F, 0x85, 0x98, 0xEA, 0x4B, 0x6A, 0x74, 0xB1, 0x5C, 0x2F,
    0x1C, 0xCD, 0xE6, 0x87, 0x28, 0x81, 0xF8, 0x93, 0xA2, 0x1D, 0xE9, 0x3D, 0xFE, 0x97, 0x0C, 0xD5,
];

/// Writes the storage key of `Balances::InactiveIssuance` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `Balances::InactiveIssuance`.
pub fn decode(input: &[u8]) -> Result<TaoBalance, DecodeError> {
    fixed::complete(input, TaoBalance::decode)
}
