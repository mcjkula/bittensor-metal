//! The readers for tags 128 through 143.

use crate::events::subtensor_module::Event;
use crate::events::subtensor_module::payloads_16::{
    ActivityCutoffFactorMilliSet, AutoParentDelegationEnabledSet, BurnHalfLifeSet,
    BurnIncreaseMultSet, LockMoved, StakeLocked, StakeUnlocked, TransactionFeePaidWithAlpha,
};
use crate::events::subtensor_module::payloads_17::{
    EpochDeferred, EpochSkipped, EpochTriggered, NetworkRegistrationQueued, PerpetualLockUpdated,
    RejectLockedAlphaUpdated, StakeAndHotkeyTransferred, SubnetOwnerChanged,
};
use crate::fixed::{self, DecodeError};
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::substrate_fixed::fixed_u128::FixedU128;
use crate::registry::subtensor_runtime_common::currency::alpha_balance::AlphaBalance;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;
use crate::registry::variants::pallet_subtensor_pallet_event_view_network_registration_queued_identity;

/// Reads the payload of a tag from 128 through 143.
pub(crate) fn read(tag: u8, rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    match tag {
        128 => read_128(rest),
        129 => read_129(rest),
        130 => read_130(rest),
        131 => read_131(rest),
        132 => read_132(rest),
        133 => read_133(rest),
        134 => read_134(rest),
        135 => read_135(rest),
        136 => read_136(rest),
        137 => read_137(rest),
        138 => read_138(rest),
        139 => read_139(rest),
        140 => read_140(rest),
        141 => read_141(rest),
        142 => read_142(rest),
        143 => read_143(rest),
        _ => Err(DecodeError::InvalidTag),
    }
}

/// Reads the fields of `TransactionFeePaidWithAlpha`.
fn read_128(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (who, rest) = AccountId32::decode(rest)?;
    let (netuid, rest) = NetUid::decode(rest)?;
    let (alpha_fee, rest) = AlphaBalance::decode(rest)?;
    let (tao_amount, rest) = TaoBalance::decode(rest)?;
    Ok((
        Event::TransactionFeePaidWithAlpha(TransactionFeePaidWithAlpha {
            who,
            netuid,
            alpha_fee,
            tao_amount,
        }),
        rest,
    ))
}

/// Reads the fields of `BurnHalfLifeSet`.
fn read_129(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (burn_half_life, rest) = fixed::scalar::<u16>(rest)?;
    Ok((Event::BurnHalfLifeSet(BurnHalfLifeSet { netuid, burn_half_life }), rest))
}

/// Reads the fields of `BurnIncreaseMultSet`.
fn read_130(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (burn_increase_mult, rest) = FixedU128::decode(rest)?;
    Ok((Event::BurnIncreaseMultSet(BurnIncreaseMultSet { netuid, burn_increase_mult }), rest))
}

/// Reads the fields of `AutoParentDelegationEnabledSet`.
fn read_131(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (hotkey, rest) = AccountId32::decode(rest)?;
    let (enabled, rest) = fixed::boolean(rest)?;
    Ok((
        Event::AutoParentDelegationEnabledSet(AutoParentDelegationEnabledSet { hotkey, enabled }),
        rest,
    ))
}

/// Reads the fields of `StakeLocked`.
fn read_132(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (coldkey, rest) = AccountId32::decode(rest)?;
    let (hotkey, rest) = AccountId32::decode(rest)?;
    let (netuid, rest) = NetUid::decode(rest)?;
    let (amount, rest) = AlphaBalance::decode(rest)?;
    Ok((Event::StakeLocked(StakeLocked { coldkey, hotkey, netuid, amount }), rest))
}

/// Reads the fields of `StakeUnlocked`.
fn read_133(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (coldkey, rest) = AccountId32::decode(rest)?;
    let (hotkey, rest) = AccountId32::decode(rest)?;
    let (netuid, rest) = NetUid::decode(rest)?;
    let (amount, rest) = AlphaBalance::decode(rest)?;
    Ok((Event::StakeUnlocked(StakeUnlocked { coldkey, hotkey, netuid, amount }), rest))
}

/// Reads the fields of `LockMoved`.
fn read_134(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (coldkey, rest) = AccountId32::decode(rest)?;
    let (origin_hotkey, rest) = AccountId32::decode(rest)?;
    let (destination_hotkey, rest) = AccountId32::decode(rest)?;
    let (netuid, rest) = NetUid::decode(rest)?;
    Ok((Event::LockMoved(LockMoved { coldkey, origin_hotkey, destination_hotkey, netuid }), rest))
}

/// Reads the fields of `ActivityCutoffFactorMilliSet`.
fn read_135(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (factor_milli, rest) = fixed::scalar::<u32>(rest)?;
    Ok((
        Event::ActivityCutoffFactorMilliSet(ActivityCutoffFactorMilliSet { netuid, factor_milli }),
        rest,
    ))
}

/// Reads the fields of `EpochTriggered`.
fn read_136(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (by, rest) = AccountId32::decode(rest)?;
    let (fires_at, rest) = fixed::scalar::<u64>(rest)?;
    Ok((Event::EpochTriggered(EpochTriggered { netuid, by, fires_at }), rest))
}

/// Reads the fields of `EpochDeferred`.
fn read_137(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (from_block, rest) = fixed::scalar::<u64>(rest)?;
    let (to_block, rest) = fixed::scalar::<u64>(rest)?;
    Ok((Event::EpochDeferred(EpochDeferred { netuid, from_block, to_block }), rest))
}

/// Reads the fields of `EpochSkipped`.
fn read_138(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (block, rest) = fixed::scalar::<u64>(rest)?;
    Ok((Event::EpochSkipped(EpochSkipped { netuid, block }), rest))
}

/// Reads the fields of `SubnetOwnerChanged`.
fn read_139(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (old_coldkey, rest) = AccountId32::decode(rest)?;
    let (new_coldkey, rest) = AccountId32::decode(rest)?;
    Ok((Event::SubnetOwnerChanged(SubnetOwnerChanged { netuid, old_coldkey, new_coldkey }), rest))
}

/// Reads the fields of `PerpetualLockUpdated`.
fn read_140(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (coldkey, rest) = AccountId32::decode(rest)?;
    let (netuid, rest) = NetUid::decode(rest)?;
    let (enabled, rest) = fixed::boolean(rest)?;
    Ok((Event::PerpetualLockUpdated(PerpetualLockUpdated { coldkey, netuid, enabled }), rest))
}

/// Reads the fields of `NetworkRegistrationQueued`.
fn read_141(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (coldkey, rest) = AccountId32::decode(rest)?;
    let (hotkey, rest) = AccountId32::decode(rest)?;
    let (mechid, rest) = fixed::scalar::<u16>(rest)?;
    let (identity, rest) =
        pallet_subtensor_pallet_event_view_network_registration_queued_identity::read(rest)?;
    let (lock_amount, rest) = TaoBalance::decode(rest)?;
    let (median_subnet_alpha_price, rest) = FixedU128::decode(rest)?;
    let (registration_block, rest) = fixed::scalar::<u64>(rest)?;
    Ok((
        Event::NetworkRegistrationQueued(NetworkRegistrationQueued {
            coldkey,
            hotkey,
            mechid,
            identity,
            lock_amount,
            median_subnet_alpha_price,
            registration_block,
        }),
        rest,
    ))
}

/// Reads the fields of `RejectLockedAlphaUpdated`.
fn read_142(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (coldkey, rest) = AccountId32::decode(rest)?;
    let (enabled, rest) = fixed::boolean(rest)?;
    Ok((Event::RejectLockedAlphaUpdated(RejectLockedAlphaUpdated { coldkey, enabled }), rest))
}

/// Reads the fields of `StakeAndHotkeyTransferred`.
fn read_143(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (origin_coldkey, rest) = AccountId32::decode(rest)?;
    let (destination_coldkey, rest) = AccountId32::decode(rest)?;
    let (origin_hotkey, rest) = AccountId32::decode(rest)?;
    let (destination_hotkey, rest) = AccountId32::decode(rest)?;
    let (origin_netuid, rest) = NetUid::decode(rest)?;
    let (destination_netuid, rest) = NetUid::decode(rest)?;
    let (amount, rest) = TaoBalance::decode(rest)?;
    Ok((
        Event::StakeAndHotkeyTransferred(StakeAndHotkeyTransferred {
            origin_coldkey,
            destination_coldkey,
            origin_hotkey,
            destination_hotkey,
            origin_netuid,
            destination_netuid,
            amount,
        }),
        rest,
    ))
}
