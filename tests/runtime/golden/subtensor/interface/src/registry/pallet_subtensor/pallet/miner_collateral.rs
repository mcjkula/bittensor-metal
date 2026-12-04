//! The type `pallet_subtensor::pallet::MinerCollateralState`.

use crate::fixed::DecodeError;
use crate::registry::substrate_fixed::fixed_u128::FixedU128;
use crate::registry::subtensor_runtime_common::currency::alpha_balance::AlphaBalance;

/// The layout of `pallet_subtensor::pallet::MinerCollateralState`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct MinerCollateral {
    /// The field `locked`, of type `subtensor_runtime_common::currency::AlphaBalance`.
    pub locked: AlphaBalance,
    /// The field `drain_ratio`, of type `substrate_fixed::FixedU128`.
    pub drain_ratio: FixedU128,
    /// The field `min_locked`, of type `subtensor_runtime_common::currency::AlphaBalance`.
    pub min_locked: AlphaBalance,
    /// The field `earned`, of type `subtensor_runtime_common::currency::AlphaBalance`.
    pub earned: AlphaBalance,
}

const _: () = assert!(
    size_of::<MinerCollateral>() == 40,
    "`BittensorMetalNodeSubtensorPalletSubtensorPalletMinerCollateral` is 40 bytes"
);
const _: () = assert!(
    align_of::<MinerCollateral>() == 8,
    "`BittensorMetalNodeSubtensorPalletSubtensorPalletMinerCollateral` is aligned to 8"
);

impl MinerCollateral {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 40;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (locked, rest) = AlphaBalance::decode(rest)?;
        let (drain_ratio, rest) = FixedU128::decode(rest)?;
        let (min_locked, rest) = AlphaBalance::decode(rest)?;
        let (earned, rest) = AlphaBalance::decode(rest)?;
        Ok((Self { locked, drain_ratio, min_locked, earned }, rest))
    }
}
