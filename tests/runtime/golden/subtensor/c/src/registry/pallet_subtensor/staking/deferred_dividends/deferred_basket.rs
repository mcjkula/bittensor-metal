//! The type `pallet_subtensor::staking::deferred_dividends::DeferredBasketState`.

use runtime_interface::registry::pallet_subtensor::staking::deferred_dividends::deferred_basket::{
    DeferredBasket, DeferredBasketRate,
};

/// The fixed C representation of
/// `pallet_subtensor::staking::deferred_dividends::DeferredBasketState` with initialized
/// padding.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct DeferredBasketRecord {
    /// The C field `generation` of this record.
    pub generation: u64,
    /// The C field `rate` of this record.
    pub rate: DeferredBasketRate,
    /// The C field `debt_count` of this record.
    pub debt_count: u32,
    /// The initialized bytes of this C layout gap.
    pub tail_padding: [u8; 4],
}

const _: () = assert!(
    size_of::<DeferredBasketRecord>() == 32 && align_of::<DeferredBasketRecord>() == 8,
    "every output byte is initialized"
);

impl From<DeferredBasket> for DeferredBasketRecord {
    fn from(value: DeferredBasket) -> Self {
        Self {
            generation: value.generation,
            rate: value.rate,
            debt_count: value.debt_count,
            tail_padding: [0; 4],
        }
    }
}
