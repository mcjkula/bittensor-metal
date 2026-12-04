//! The type the field `shares_per_alpha` of
//! `pallet_subtensor::staking::deferred_dividends::DeferredBasketConversion`.

use crate::fixed::{self, DecodeError};

/// The layout of the field `shares_per_alpha` of
/// `pallet_subtensor::staking::deferred_dividends::DeferredBasketConversion`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct DeferredBasketConversionSharesPerAlpha {
    /// The field `bits`, of type `i128`.
    pub bits: [u8; Self::BITS_BYTES],
}

const _: () = assert!(
    size_of::<DeferredBasketConversionSharesPerAlpha>() == 16,
    "the C struct of the field `shares_per_alpha` of `pallet_subtensor::staking::deferred_dividends::DeferredBasketConversion` is 16 bytes"
);
const _: () = assert!(
    align_of::<DeferredBasketConversionSharesPerAlpha>() == 1,
    "the C struct of the field `shares_per_alpha` of `pallet_subtensor::staking::deferred_dividends::DeferredBasketConversion` is aligned to 1"
);

impl DeferredBasketConversionSharesPerAlpha {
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

/// The layout of the field `cash_per_alpha` of
/// `pallet_subtensor::staking::deferred_dividends::DeferredBasketConversion`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct DeferredBasketConversionCashPerAlpha {
    /// The field `bits`, of type `i128`.
    pub bits: [u8; Self::BITS_BYTES],
}

const _: () = assert!(
    size_of::<DeferredBasketConversionCashPerAlpha>() == 16,
    "the C struct of the field `cash_per_alpha` of `pallet_subtensor::staking::deferred_dividends::DeferredBasketConversion` is 16 bytes"
);
const _: () = assert!(
    align_of::<DeferredBasketConversionCashPerAlpha>() == 1,
    "the C struct of the field `cash_per_alpha` of `pallet_subtensor::staking::deferred_dividends::DeferredBasketConversion` is aligned to 1"
);

impl DeferredBasketConversionCashPerAlpha {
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

/// The layout of `pallet_subtensor::staking::deferred_dividends::DeferredBasketConversion`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct DeferredBasketConversion {
    /// The field `shares_per_alpha`, of type `substrate_fixed::FixedI128`.
    pub shares_per_alpha: DeferredBasketConversionSharesPerAlpha,
    /// The field `cash_per_alpha`, of type `substrate_fixed::FixedI128`.
    pub cash_per_alpha: DeferredBasketConversionCashPerAlpha,
    /// The field `debt_count`, of type `u32`.
    pub debt_count: u32,
}

const _: () = assert!(
    size_of::<DeferredBasketConversion>() == 36,
    "`BittensorMetalNodeSubtensorPalletSubtensorStakingDeferredDividendsDeferredBasketConversion` is 36 bytes"
);
const _: () = assert!(
    align_of::<DeferredBasketConversion>() == 4,
    "`BittensorMetalNodeSubtensorPalletSubtensorStakingDeferredDividendsDeferredBasketConversion` is aligned to 4"
);

impl DeferredBasketConversion {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 36;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (shares_per_alpha, rest) = DeferredBasketConversionSharesPerAlpha::decode(rest)?;
        let (cash_per_alpha, rest) = DeferredBasketConversionCashPerAlpha::decode(rest)?;
        let (debt_count, rest) = fixed::scalar::<u32>(rest)?;
        Ok((Self { shares_per_alpha, cash_per_alpha, debt_count }, rest))
    }
}
