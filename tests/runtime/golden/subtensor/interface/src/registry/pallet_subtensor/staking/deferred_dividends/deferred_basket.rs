//! The type the field `rate` of
//! `pallet_subtensor::staking::deferred_dividends::DeferredBasketState`.

use crate::fixed::{self, DecodeError};

/// The layout of the field `rate` of
/// `pallet_subtensor::staking::deferred_dividends::DeferredBasketState`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct DeferredBasketRate {
    /// The field `bits`, of type `i128`.
    pub bits: [u8; Self::BITS_BYTES],
}

const _: () = assert!(
    size_of::<DeferredBasketRate>() == 16,
    "the C struct of the field `rate` of `pallet_subtensor::staking::deferred_dividends::DeferredBasketState` is 16 bytes"
);
const _: () = assert!(
    align_of::<DeferredBasketRate>() == 1,
    "the C struct of the field `rate` of `pallet_subtensor::staking::deferred_dividends::DeferredBasketState` is aligned to 1"
);

impl DeferredBasketRate {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 16;

    /// The elements of the field `bits`.
    pub const BITS_BYTES: usize = 16;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (bits, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 16])?;
        Ok((Self { bits }, rest))
    }
}

/// The layout of `pallet_subtensor::staking::deferred_dividends::DeferredBasketState`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct DeferredBasket {
    /// The field `generation`, of type `u64`.
    pub generation: u64,
    /// The field `rate`, of type `substrate_fixed::FixedI128`.
    pub rate: DeferredBasketRate,
    /// The field `debt_count`, of type `u32`.
    pub debt_count: u32,
}

const _: () = assert!(
    size_of::<DeferredBasket>() == 32,
    "`BittensorMetalNodeSubtensorPalletSubtensorStakingDeferredDividendsDeferredBasket` is 32 bytes"
);
const _: () = assert!(
    align_of::<DeferredBasket>() == 8,
    "`BittensorMetalNodeSubtensorPalletSubtensorStakingDeferredDividendsDeferredBasket` is aligned to 8"
);

impl DeferredBasket {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 28;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (generation, rest) = fixed::scalar::<u64>(rest)?;
        let (rate, rest) = DeferredBasketRate::decode(rest)?;
        let (debt_count, rest) = fixed::scalar::<u32>(rest)?;
        Ok((Self { generation, rate, debt_count }, rest))
    }
}
