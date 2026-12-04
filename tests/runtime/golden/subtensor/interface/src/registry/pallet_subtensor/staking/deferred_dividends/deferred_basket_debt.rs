//! The type the field `amount` of
//! `pallet_subtensor::staking::deferred_dividends::DeferredBasketDebt`.

use crate::fixed::{self, DecodeError};

/// The layout of the field `amount` of
/// `pallet_subtensor::staking::deferred_dividends::DeferredBasketDebt`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct DeferredBasketDebtAmount {
    /// The field `bits`, of type `i128`.
    pub bits: [u8; Self::BITS_BYTES],
}

const _: () = assert!(
    size_of::<DeferredBasketDebtAmount>() == 16,
    "the C struct of the field `amount` of `pallet_subtensor::staking::deferred_dividends::DeferredBasketDebt` is 16 bytes"
);
const _: () = assert!(
    align_of::<DeferredBasketDebtAmount>() == 1,
    "the C struct of the field `amount` of `pallet_subtensor::staking::deferred_dividends::DeferredBasketDebt` is aligned to 1"
);

impl DeferredBasketDebtAmount {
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

/// The layout of `pallet_subtensor::staking::deferred_dividends::DeferredBasketDebt`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct DeferredBasketDebt {
    /// The field `generation`, of type `u64`.
    pub generation: u64,
    /// The field `amount`, of type `substrate_fixed::FixedI128`.
    pub amount: DeferredBasketDebtAmount,
}

const _: () = assert!(
    size_of::<DeferredBasketDebt>() == 24,
    "`BittensorMetalNodeSubtensorPalletSubtensorStakingDeferredDividendsDeferredBasketDebt` is 24 bytes"
);
const _: () = assert!(
    align_of::<DeferredBasketDebt>() == 8,
    "`BittensorMetalNodeSubtensorPalletSubtensorStakingDeferredDividendsDeferredBasketDebt` is aligned to 8"
);

impl DeferredBasketDebt {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 24;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (generation, rest) = fixed::scalar::<u64>(rest)?;
        let (amount, rest) = DeferredBasketDebtAmount::decode(rest)?;
        Ok((Self { generation, amount }, rest))
    }
}
