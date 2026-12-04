//! The storage entry `SubtensorModule::TotalStake`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The key of the storage entry `SubtensorModule::TotalStake`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0x4F, 0x85, 0xA3, 0x60, 0x32, 0x59, 0x38, 0x4A, 0x5F, 0xA5, 0x49, 0x4B, 0x7D, 0x7F, 0xDB, 0x8C,
];

/// Writes the storage key of `SubtensorModule::TotalStake` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::TotalStake`.
pub fn decode(input: &[u8]) -> Result<TaoBalance, DecodeError> {
    fixed::complete(input, TaoBalance::decode)
}
