//! The type `pallet_subtensor::pallet::BetaIndexSnapshotOf`.

use crate::fixed::{self, DecodeError};
use crate::registry::substrate_fixed::fixed_u128::FixedU128;

/// The layout of `pallet_subtensor::pallet::BetaIndexSnapshotOf`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct BetaIndexSnapshotOf {
    /// The field `bag_level`, of type `substrate_fixed::FixedU128`.
    pub bag_level: FixedU128,
    /// The field `stake_level`, of type `substrate_fixed::FixedU128`.
    pub stake_level: FixedU128,
    /// The field `block`, of type `u64`.
    pub block: u64,
}

const _: () = assert!(
    size_of::<BetaIndexSnapshotOf>() == 40,
    "`BittensorMetalNodeSubtensorPalletSubtensorPalletBetaIndexSnapshotOf` is 40 bytes"
);
const _: () = assert!(
    align_of::<BetaIndexSnapshotOf>() == 8,
    "`BittensorMetalNodeSubtensorPalletSubtensorPalletBetaIndexSnapshotOf` is aligned to 8"
);

impl BetaIndexSnapshotOf {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 40;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (bag_level, rest) = FixedU128::decode(rest)?;
        let (stake_level, rest) = FixedU128::decode(rest)?;
        let (block, rest) = fixed::scalar::<u64>(rest)?;
        Ok((Self { bag_level, stake_level, block }, rest))
    }
}
