//! The type `pallet_subtensor::pallet::TaoUsdPriceState`.

use crate::fixed::{self, DecodeError};

/// The layout of `pallet_subtensor::pallet::TaoUsdPriceState`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct TaoUsdPrice {
    /// The field `accepted`, of type `u64`.
    pub accepted: u64,
    /// The field `feed`, of type `u64`.
    pub feed: u64,
    /// The field `fed_at`, of type `u64`.
    pub fed_at: u64,
}

const _: () = assert!(
    size_of::<TaoUsdPrice>() == 24,
    "`BittensorMetalNodeSubtensorPalletSubtensorPalletTaoUsdPrice` is 24 bytes"
);
const _: () = assert!(
    align_of::<TaoUsdPrice>() == 8,
    "`BittensorMetalNodeSubtensorPalletSubtensorPalletTaoUsdPrice` is aligned to 8"
);

impl TaoUsdPrice {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 24;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (accepted, rest) = fixed::scalar::<u64>(rest)?;
        let (feed, rest) = fixed::scalar::<u64>(rest)?;
        let (fed_at, rest) = fixed::scalar::<u64>(rest)?;
        Ok((Self { accepted, feed, fed_at }, rest))
    }
}
