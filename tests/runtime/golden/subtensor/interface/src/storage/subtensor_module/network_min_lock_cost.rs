//! The storage entry `SubtensorModule::NetworkMinLockCost`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The key of the storage entry `SubtensorModule::NetworkMinLockCost`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0xAF, 0x43, 0x19, 0xA2, 0x0E, 0xD5, 0x8E, 0xD2, 0xC5, 0x49, 0xE6, 0xB6, 0xEA, 0x25, 0xFE, 0x88,
];

/// Writes the storage key of `SubtensorModule::NetworkMinLockCost` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::NetworkMinLockCost`.
pub fn decode(input: &[u8]) -> Result<TaoBalance, DecodeError> {
    fixed::complete(input, TaoBalance::decode)
}
