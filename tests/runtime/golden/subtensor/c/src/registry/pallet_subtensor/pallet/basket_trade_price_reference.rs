//! The type `pallet_subtensor.pallet.BasketTradePriceReference`.

use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::pallet_subtensor::pallet::basket_trade_price_reference;

use crate::input::Mirror;

/// The C layout of the input of `pallet_subtensor.pallet.BasketTradePriceReference`
/// (`BittensorMetalNodeSubtensorPalletSubtensorPalletBasketTradePriceReference`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct BasketTradePriceReference {
    /// The index of the variant.
    kind: u8,
}

const _: () = assert!(
    size_of::<BasketTradePriceReference>() == 1,
    "`BittensorMetalNodeSubtensorPalletSubtensorPalletBasketTradePriceReference` is 1 bytes"
);
const _: () = assert!(
    align_of::<BasketTradePriceReference>() == 1,
    "`BittensorMetalNodeSubtensorPalletSubtensorPalletBasketTradePriceReference` is aligned to 1"
);

impl Mirror for BasketTradePriceReference {
    type Native<'call> = basket_trade_price_reference::BasketTradePriceReference;

    unsafe fn native<'call>(
        &'call self,
        _lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        match self.kind {
            0 => Ok(basket_trade_price_reference::BasketTradePriceReference::SpotOnly),
            1 => Ok(basket_trade_price_reference::BasketTradePriceReference::StrictestEmaAndSpot),
            _ => Err(EncodeError::InvalidValue),
        }
    }
}
