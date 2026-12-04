//! The storage entry `SubtensorModule::TaoUsdPrice`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_subtensor::pallet::tao_usd_price::TaoUsdPrice;

/// The key of the storage entry `SubtensorModule::TaoUsdPrice`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0xBE, 0xA0, 0x65, 0x6F, 0x32, 0xD4, 0x6E, 0xFC, 0x56, 0xC6, 0xD5, 0x8D, 0xB0, 0xC9, 0xA6, 0x10,
];

/// Writes the storage key of `SubtensorModule::TaoUsdPrice` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::TaoUsdPrice`.
pub fn decode(input: &[u8]) -> Result<TaoUsdPrice, DecodeError> {
    fixed::complete(input, TaoUsdPrice::decode)
}
