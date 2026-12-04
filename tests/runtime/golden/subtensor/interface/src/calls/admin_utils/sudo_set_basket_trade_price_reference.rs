//! The call `AdminUtils::sudo_set_basket_trade_price_reference`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::pallet_subtensor::pallet::basket_trade_price_reference::BasketTradePriceReference;

/// The index of the pallet `AdminUtils` in the runtime.
pub const PALLET_INDEX: u8 = 19;

/// The index of the call `AdminUtils::sudo_set_basket_trade_price_reference` in its pallet.
pub const CALL_INDEX: u8 = 130;

/// The input of the arguments of the call `AdminUtils::sudo_set_basket_trade_price_reference`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments {
    /// The field `reference`, of type `pallet_subtensor::pallet::BasketTradePriceReference`.
    pub reference: BasketTradePriceReference,
}

impl Encode for Arguments {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, self.reference.encoded_len(lent)?)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = self.reference.write(rest)?;
        Ok(rest)
    }
}
