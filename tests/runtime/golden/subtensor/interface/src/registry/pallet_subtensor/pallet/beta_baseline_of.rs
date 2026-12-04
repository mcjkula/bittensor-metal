//! The type `pallet_subtensor::pallet::BetaBaselineOf`.

use crate::fixed::{self, DecodeError};
use crate::registry::substrate_fixed::fixed_i128::FixedI128;
use crate::registry::substrate_fixed::fixed_u128::FixedU128;

/// The layout of `pallet_subtensor::pallet::BetaBaselineOf`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct BetaBaselineOf {
    /// The field `price_divisor`, of type `substrate_fixed::FixedU128`.
    pub price_divisor: FixedU128,
    /// The field `rate0`, of type `substrate_fixed::FixedI128`.
    pub rate0: FixedI128,
    /// The field `tr_splice`, of type `substrate_fixed::FixedU128`.
    pub tr_splice: FixedU128,
    /// The field `first_block`, of type `u64`.
    pub first_block: u64,
}

const _: () = assert!(
    size_of::<BetaBaselineOf>() == 56,
    "`BittensorMetalNodeSubtensorPalletSubtensorPalletBetaBaselineOf` is 56 bytes"
);
const _: () = assert!(
    align_of::<BetaBaselineOf>() == 8,
    "`BittensorMetalNodeSubtensorPalletSubtensorPalletBetaBaselineOf` is aligned to 8"
);

impl BetaBaselineOf {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 56;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (price_divisor, rest) = FixedU128::decode(rest)?;
        let (rate0, rest) = FixedI128::decode(rest)?;
        let (tr_splice, rest) = FixedU128::decode(rest)?;
        let (first_block, rest) = fixed::scalar::<u64>(rest)?;
        Ok((Self { price_divisor, rate0, tr_splice, first_block }, rest))
    }
}
