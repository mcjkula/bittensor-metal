//! The storage entry `SubtensorModule::NetworkLastLockCost`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The key of the storage entry `SubtensorModule::NetworkLastLockCost`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0xDE, 0x7B, 0x71, 0xFA, 0xEA, 0x4B, 0x83, 0x18, 0x8E, 0x1A, 0xA2, 0x2B, 0x1F, 0x79, 0x23, 0x7C,
];

/// Writes the storage key of `SubtensorModule::NetworkLastLockCost` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::NetworkLastLockCost`.
pub fn decode(input: &[u8]) -> Result<TaoBalance, DecodeError> {
    fixed::complete(input, TaoBalance::decode)
}
