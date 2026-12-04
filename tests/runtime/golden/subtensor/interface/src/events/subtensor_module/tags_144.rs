//! The readers for tags 144 through 159.

use crate::events::subtensor_module::Event;
use crate::events::subtensor_module::payloads_18::{
    BasketAlphaWrittenOff, BasketSwapped, BetaBaselineStamped, CollateralLocked,
    LiquidAlphaConsensusModeSet, MinCollateralSet, SharePoolDenominatorReconciled,
    SubnetLeaseDividendSkipped,
};
use crate::events::subtensor_module::payloads_19::{
    BasketClaimDustSkipped, EpochConsensusSet, HotkeySwapStakeRetained,
    NetworkRegistrationCancelled, NullUidsPruningProgress, RejectStakingHotkeyGrowthUpdated,
    SubnetEmissionWeightsSet, TaoUsdPriceFed,
};
use crate::fixed::{self, DecodeError};
use crate::registry::pallet_subtensor::pallet::consensus_mode::ConsensusMode;
use crate::registry::pallet_subtensor::pallet::epoch_consensus::EpochConsensus;
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::sp_runtime::dispatch_error;
use crate::registry::subtensor_runtime_common::currency::alpha_balance::AlphaBalance;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;
use crate::sequence::pallet_subtensor_pallet_event_view_subnet_emission_weights_set_weights::Cursor;

/// Reads the payload of a tag from 144 through 159.
pub(crate) fn read(tag: u8, rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    match tag {
        144 => read_144(rest),
        145 => read_145(rest),
        146 => read_146(rest),
        147 => read_147(rest),
        148 => read_148(rest),
        149 => read_149(rest),
        150 => read_150(rest),
        151 => read_151(rest),
        152 => read_152(rest),
        153 => read_153(rest),
        154 => read_154(rest),
        155 => read_155(rest),
        156 => read_156(rest),
        157 => read_157(rest),
        158 => read_158(rest),
        159 => read_159(rest),
        _ => Err(DecodeError::InvalidTag),
    }
}

/// Reads the fields of `CollateralLocked`.
fn read_144(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (hotkey, rest) = AccountId32::decode(rest)?;
    let (locked, rest) = AlphaBalance::decode(rest)?;
    let (total_locked, rest) = AlphaBalance::decode(rest)?;
    Ok((Event::CollateralLocked(CollateralLocked { netuid, hotkey, locked, total_locked }), rest))
}

/// Reads the fields of `MinCollateralSet`.
fn read_145(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (hotkey, rest) = AccountId32::decode(rest)?;
    let (min_locked, rest) = AlphaBalance::decode(rest)?;
    Ok((Event::MinCollateralSet(MinCollateralSet { netuid, hotkey, min_locked }), rest))
}

/// Reads the fields of `LiquidAlphaConsensusModeSet`.
fn read_146(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = ConsensusMode::read(rest)?;
    Ok((Event::LiquidAlphaConsensusModeSet(LiquidAlphaConsensusModeSet { field_0, field_1 }), rest))
}

/// Reads the fields of `BetaBaselineStamped`.
fn read_147(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (hotkey, rest) = AccountId32::decode(rest)?;
    Ok((Event::BetaBaselineStamped(BetaBaselineStamped { hotkey }), rest))
}

/// Reads the fields of `BasketAlphaWrittenOff`.
fn read_148(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (hotkey, rest) = AccountId32::decode(rest)?;
    let (netuid, rest) = NetUid::decode(rest)?;
    let (alpha, rest) = AlphaBalance::decode(rest)?;
    Ok((Event::BasketAlphaWrittenOff(BasketAlphaWrittenOff { hotkey, netuid, alpha }), rest))
}

/// Reads the fields of `SubnetLeaseDividendSkipped`.
fn read_149(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (lease_id, rest) = fixed::scalar::<u32>(rest)?;
    let (contributor, rest) = AccountId32::decode(rest)?;
    let (alpha, rest) = AlphaBalance::decode(rest)?;
    Ok((
        Event::SubnetLeaseDividendSkipped(SubnetLeaseDividendSkipped {
            lease_id,
            contributor,
            alpha,
        }),
        rest,
    ))
}

/// Reads the fields of `SharePoolDenominatorReconciled`.
fn read_150(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (hotkey, rest) = AccountId32::decode(rest)?;
    let (netuid, rest) = NetUid::decode(rest)?;
    Ok((
        Event::SharePoolDenominatorReconciled(SharePoolDenominatorReconciled { hotkey, netuid }),
        rest,
    ))
}

/// Reads the fields of `BasketSwapped`.
fn read_151(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (hotkey, rest) = AccountId32::decode(rest)?;
    let (origin_netuid, rest) = NetUid::decode(rest)?;
    let (destination_netuid, rest) = NetUid::decode(rest)?;
    let (alpha_sold, rest) = AlphaBalance::decode(rest)?;
    let (tao_mid, rest) = TaoBalance::decode(rest)?;
    let (alpha_bought, rest) = AlphaBalance::decode(rest)?;
    Ok((
        Event::BasketSwapped(BasketSwapped {
            hotkey,
            origin_netuid,
            destination_netuid,
            alpha_sold,
            tao_mid,
            alpha_bought,
        }),
        rest,
    ))
}

/// Reads the fields of `BasketClaimDustSkipped`.
fn read_152(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (hotkey, rest) = AccountId32::decode(rest)?;
    let (coldkey, rest) = AccountId32::decode(rest)?;
    let (rows, rest) = fixed::scalar::<u32>(rest)?;
    let (forfeited_tao_est, rest) = TaoBalance::decode(rest)?;
    Ok((
        Event::BasketClaimDustSkipped(BasketClaimDustSkipped {
            hotkey,
            coldkey,
            rows,
            forfeited_tao_est,
        }),
        rest,
    ))
}

/// Reads the fields of `NetworkRegistrationCancelled`.
fn read_153(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (coldkey, rest) = AccountId32::decode(rest)?;
    let (hotkey, rest) = AccountId32::decode(rest)?;
    let (lock_id, rest) = fixed::scalar::<u32>(rest)?;
    let (error, rest) = dispatch_error::read(rest)?;
    Ok((
        Event::NetworkRegistrationCancelled(NetworkRegistrationCancelled {
            coldkey,
            hotkey,
            lock_id,
            error,
        }),
        rest,
    ))
}

/// Reads the fields of `EpochConsensusSet`.
fn read_154(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = EpochConsensus::read(rest)?;
    Ok((Event::EpochConsensusSet(EpochConsensusSet { field_0, field_1 }), rest))
}

/// Reads the fields of `NullUidsPruningProgress`.
fn read_155(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (target, rest) = fixed::scalar::<u16>(rest)?;
    let (remaining, rest) = fixed::scalar::<u16>(rest)?;
    let (removed, rest) = fixed::scalar::<u16>(rest)?;
    let (cleared_commits, rest) = fixed::scalar::<u32>(rest)?;
    Ok((
        Event::NullUidsPruningProgress(NullUidsPruningProgress {
            netuid,
            target,
            remaining,
            removed,
            cleared_commits,
        }),
        rest,
    ))
}

/// Reads the fields of `RejectStakingHotkeyGrowthUpdated`.
fn read_156(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (coldkey, rest) = AccountId32::decode(rest)?;
    let (enabled, rest) = fixed::boolean(rest)?;
    Ok((
        Event::RejectStakingHotkeyGrowthUpdated(RejectStakingHotkeyGrowthUpdated {
            coldkey,
            enabled,
        }),
        rest,
    ))
}

/// Reads the fields of `HotkeySwapStakeRetained`.
fn read_157(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (coldkey, rest) = AccountId32::decode(rest)?;
    let (old_hotkey, rest) = AccountId32::decode(rest)?;
    let (new_hotkey, rest) = AccountId32::decode(rest)?;
    let (netuid, rest) = NetUid::decode(rest)?;
    Ok((
        Event::HotkeySwapStakeRetained(HotkeySwapStakeRetained {
            coldkey,
            old_hotkey,
            new_hotkey,
            netuid,
        }),
        rest,
    ))
}

/// Reads the fields of `SubnetEmissionWeightsSet`.
fn read_158(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (weights, rest) = Cursor::read_event(rest)?;
    Ok((Event::SubnetEmissionWeightsSet(SubnetEmissionWeightsSet { netuid, weights }), rest))
}

/// Reads the fields of `TaoUsdPriceFed`.
fn read_159(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (price, rest) = fixed::scalar::<u64>(rest)?;
    Ok((Event::TaoUsdPriceFed(TaoUsdPriceFed { price }), rest))
}
