//! The storage entry `Balances::TotalIssuance`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The key of the storage entry `Balances::TotalIssuance`.
pub const KEY: [u8; 32] = [
    0xC2, 0x26, 0x12, 0x76, 0xCC, 0x9D, 0x1F, 0x85, 0x98, 0xEA, 0x4B, 0x6A, 0x74, 0xB1, 0x5C, 0x2F,
    0x57, 0xC8, 0x75, 0xE4, 0xCF, 0xF7, 0x41, 0x48, 0xE4, 0x62, 0x8F, 0x26, 0x4B, 0x97, 0x4C, 0x80,
];

/// Writes the storage key of `Balances::TotalIssuance` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `Balances::TotalIssuance`.
pub fn decode(input: &[u8]) -> Result<TaoBalance, DecodeError> {
    fixed::complete(input, TaoBalance::decode)
}
