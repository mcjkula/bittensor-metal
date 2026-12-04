//! The storage entry `SubtensorModule::BasketTradePriceReferenceMode`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_subtensor::pallet::basket_trade_price_reference::BasketTradePriceReference;

/// Decodes the entire SCALE encoding of the `SubtensorModule::BasketTradePriceReferenceMode`
/// stored value.
pub fn decode(encoded: &[u8]) -> Result<BasketTradePriceReference, DecodeError> {
    fixed::complete(encoded, BasketTradePriceReference::read)
}
/// The key of the storage entry `SubtensorModule::BasketTradePriceReferenceMode`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0x7B, 0xFA, 0x67, 0xA9, 0x39, 0xBA, 0xE4, 0xC9, 0x3C, 0x1A, 0xAB, 0x13, 0x7C, 0x4A, 0x5A, 0x41,
];

/// Writes the storage key of `SubtensorModule::BasketTradePriceReferenceMode` and returns its
/// length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
