//! The type `pallet_subtensor.subnets.dissolution.DissolveCleanupStatus`.

use crate::fixed::{self, DecodeError};

/// The SCALE variants of `pallet_subtensor.subnets.dissolution.DissolveCleanupStatus`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum DissolveCleanupPhase {
    /// The upstream `SubnetRootDividendsRootClaimable` variant.
    SubnetRootDividendsRootClaimable = 0,
    /// The upstream `SubnetRootDividendsRootClaimed` variant.
    SubnetRootDividendsRootClaimed = 1,
    /// The upstream `AlphaInOutStakesGetTotalAlphaValue` variant.
    AlphaInOutStakesGetTotalAlphaValue = 2,
    /// The upstream `AlphaInOutStakesSettleStakes` variant.
    AlphaInOutStakesSettleStakes = 3,
    /// The upstream `AlphaInOutStakesAlpha` variant.
    AlphaInOutStakesAlpha = 4,
    /// The upstream `AlphaInOutStakesHotkeyTotals` variant.
    AlphaInOutStakesHotkeyTotals = 5,
    /// The upstream `AlphaInOutStakesLocks` variant.
    AlphaInOutStakesLocks = 6,
    /// The upstream `AlphaInOutStakesDecayingLocks` variant.
    AlphaInOutStakesDecayingLocks = 7,
    /// The upstream `AlphaInOutStakes` variant.
    AlphaInOutStakes = 8,
    /// The upstream `ProtocolLiquidity` variant.
    ProtocolLiquidity = 9,
    /// The upstream `PurgeNetuid` variant.
    PurgeNetuid = 10,
    /// The upstream `NetworkIsNetworkMember` variant.
    NetworkIsNetworkMember = 11,
    /// The upstream `NetworkParameters` variant.
    NetworkParameters = 12,
    /// The upstream `NetworkMapParameters` variant.
    NetworkMapParameters = 13,
    /// The upstream `NetworkUpdateWeightsOnRoot` variant.
    NetworkUpdateWeightsOnRoot = 14,
    /// The upstream `NetworkChildkeyTake` variant.
    NetworkChildkeyTake = 15,
    /// The upstream `NetworkChildkeys` variant.
    NetworkChildkeys = 16,
    /// The upstream `NetworkParentkeys` variant.
    NetworkParentkeys = 17,
    /// The upstream `NetworkLastHotkeyEmissionOnNetuid` variant.
    NetworkLastHotkeyEmissionOnNetuid = 18,
    /// The upstream `NetworkTotalHotkeyAlphaLastEpoch` variant.
    NetworkTotalHotkeyAlphaLastEpoch = 19,
    /// The upstream `NetworkTransactionKeyLastBlock` variant.
    NetworkTransactionKeyLastBlock = 20,
    /// The upstream `NetworkLock` variant.
    NetworkLock = 21,
    /// The upstream `NetworkDecayingLock` variant.
    NetworkDecayingLock = 22,
    /// The upstream `SubnetBasketHoldingsToRoot` variant.
    SubnetBasketHoldingsToRoot = 23,
    /// The upstream `NetworkPendingBasketDeposits` variant.
    NetworkPendingBasketDeposits = 24,
    /// The upstream `NetworkAlphaAssetCounters` variant.
    NetworkAlphaAssetCounters = 25,
}

const _: () = assert!(
    size_of::<DissolveCleanupPhase>() == 1 && align_of::<DissolveCleanupPhase>() == 1,
    "one SCALE tag byte"
);

impl DissolveCleanupPhase {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::SubnetRootDividendsRootClaimable,
            1 => Self::SubnetRootDividendsRootClaimed,
            2 => Self::AlphaInOutStakesGetTotalAlphaValue,
            3 => Self::AlphaInOutStakesSettleStakes,
            4 => Self::AlphaInOutStakesAlpha,
            5 => Self::AlphaInOutStakesHotkeyTotals,
            6 => Self::AlphaInOutStakesLocks,
            7 => Self::AlphaInOutStakesDecayingLocks,
            8 => Self::AlphaInOutStakes,
            9 => Self::ProtocolLiquidity,
            10 => Self::PurgeNetuid,
            11 => Self::NetworkIsNetworkMember,
            12 => Self::NetworkParameters,
            13 => Self::NetworkMapParameters,
            14 => Self::NetworkUpdateWeightsOnRoot,
            15 => Self::NetworkChildkeyTake,
            16 => Self::NetworkChildkeys,
            17 => Self::NetworkParentkeys,
            18 => Self::NetworkLastHotkeyEmissionOnNetuid,
            19 => Self::NetworkTotalHotkeyAlphaLastEpoch,
            20 => Self::NetworkTransactionKeyLastBlock,
            21 => Self::NetworkLock,
            22 => Self::NetworkDecayingLock,
            23 => Self::SubnetBasketHoldingsToRoot,
            24 => Self::NetworkPendingBasketDeposits,
            25 => Self::NetworkAlphaAssetCounters,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}
