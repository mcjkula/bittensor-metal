//! The type `pallet_subtensor::pallet::BetaIndexFundSampleOf`.

use crate::fixed::{self, DecodeError};
use crate::registry::substrate_fixed::fixed_u128::FixedU128;

/// The layout of `pallet_subtensor::pallet::BetaIndexFundSampleOf`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct BetaIndexFundSampleOf {
    /// The field `nav`, of type `u64`.
    pub nav: u64,
    /// The field `display`, of type `substrate_fixed::FixedU128`.
    pub display: FixedU128,
    /// The field `stake`, of type `substrate_fixed::FixedU128`.
    pub stake: FixedU128,
}

const _: () = assert!(
    size_of::<BetaIndexFundSampleOf>() == 40,
    "`BittensorMetalNodeSubtensorPalletSubtensorPalletBetaIndexFundSampleOf` is 40 bytes"
);
const _: () = assert!(
    align_of::<BetaIndexFundSampleOf>() == 8,
    "`BittensorMetalNodeSubtensorPalletSubtensorPalletBetaIndexFundSampleOf` is aligned to 8"
);

impl BetaIndexFundSampleOf {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 40;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (nav, rest) = fixed::scalar::<u64>(rest)?;
        let (display, rest) = FixedU128::decode(rest)?;
        let (stake, rest) = FixedU128::decode(rest)?;
        Ok((Self { nav, display, stake }, rest))
    }
}
