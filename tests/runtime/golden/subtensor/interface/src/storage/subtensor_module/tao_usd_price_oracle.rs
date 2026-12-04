//! The storage entry `SubtensorModule::TaoUsdPriceOracle`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::sp_core::crypto::account_id32::AccountId32;

/// The key of the storage entry `SubtensorModule::TaoUsdPriceOracle`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0x47, 0xB7, 0xA3, 0xCE, 0x69, 0x7A, 0xAB, 0x3D, 0x51, 0x83, 0x96, 0x15, 0xE6, 0x14, 0x63, 0xA2,
];

/// Writes the storage key of `SubtensorModule::TaoUsdPriceOracle` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::TaoUsdPriceOracle`.
pub fn decode(input: &[u8]) -> Result<AccountId32, DecodeError> {
    fixed::complete(input, AccountId32::decode)
}
