//! The readers for tags 112 through 127.

use crate::events::subtensor_module::Event;
use crate::events::subtensor_module::payloads_14::{
    AutoStakeDestinationSet, BasketClaimed, BasketDeposited, BasketHoldingConverted,
    BasketStakedIn, MinAllowedUidsSet, MinNonImmuneUidsSet, RootClaimed,
};
use crate::events::subtensor_module::payloads_15::{
    AddStakeBurn, ColdkeySwapCleared, NetworkDissolveCleanupCompleted,
    SubnetLeaseDividendsDistributed, VotingPowerEmaAlphaSet, VotingPowerTrackingDisableScheduled,
    VotingPowerTrackingDisabled, VotingPowerTrackingEnabled,
};
use crate::fixed::{self, DecodeError};
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::currency::alpha_balance::AlphaBalance;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// Reads the payload of a tag from 112 through 127.
pub(crate) fn read(tag: u8, rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    match tag {
        112 => read_112(rest),
        113 => read_113(rest),
        114 => read_114(rest),
        115 => read_115(rest),
        116 => read_116(rest),
        117 => read_117(rest),
        118 => read_118(rest),
        119 => read_119(rest),
        120 => read_120(rest),
        121 => read_121(rest),
        122 => read_122(rest),
        123 => read_123(rest),
        124 => read_124(rest),
        125 => read_125(rest),
        126 => read_126(rest),
        127 => read_127(rest),
        _ => Err(DecodeError::InvalidTag),
    }
}

/// Reads the fields of `MinAllowedUidsSet`.
fn read_112(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = fixed::scalar::<u16>(rest)?;
    Ok((Event::MinAllowedUidsSet(MinAllowedUidsSet { field_0, field_1 }), rest))
}

/// Reads the fields of `AutoStakeDestinationSet`.
fn read_113(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (coldkey, rest) = AccountId32::decode(rest)?;
    let (netuid, rest) = NetUid::decode(rest)?;
    let (hotkey, rest) = AccountId32::decode(rest)?;
    Ok((Event::AutoStakeDestinationSet(AutoStakeDestinationSet { coldkey, netuid, hotkey }), rest))
}

/// Reads the fields of `MinNonImmuneUidsSet`.
fn read_114(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = fixed::scalar::<u16>(rest)?;
    Ok((Event::MinNonImmuneUidsSet(MinNonImmuneUidsSet { field_0, field_1 }), rest))
}

/// Reads the fields of `RootClaimed`.
fn read_115(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (coldkey, rest) = AccountId32::decode(rest)?;
    let (tao, rest) = TaoBalance::decode(rest)?;
    Ok((Event::RootClaimed(RootClaimed { coldkey, tao }), rest))
}

/// Reads the fields of `BasketDeposited`.
fn read_116(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (hotkey, rest) = AccountId32::decode(rest)?;
    let (tao, rest) = TaoBalance::decode(rest)?;
    let (shares, rest) = fixed::scalar::<u64>(rest)?;
    Ok((Event::BasketDeposited(BasketDeposited { hotkey, tao, shares }), rest))
}

/// Reads the fields of `BasketStakedIn`.
fn read_117(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (hotkey, rest) = AccountId32::decode(rest)?;
    let (coldkey, rest) = AccountId32::decode(rest)?;
    let (tao, rest) = TaoBalance::decode(rest)?;
    let (value, rest) = TaoBalance::decode(rest)?;
    let (shares, rest) = fixed::scalar::<u64>(rest)?;
    Ok((Event::BasketStakedIn(BasketStakedIn { hotkey, coldkey, tao, value, shares }), rest))
}

/// Reads the fields of `BasketClaimed`.
fn read_118(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (hotkey, rest) = AccountId32::decode(rest)?;
    let (coldkey, rest) = AccountId32::decode(rest)?;
    let (tao, rest) = TaoBalance::decode(rest)?;
    Ok((Event::BasketClaimed(BasketClaimed { hotkey, coldkey, tao }), rest))
}

/// Reads the fields of `BasketHoldingConverted`.
fn read_119(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (hotkey, rest) = AccountId32::decode(rest)?;
    let (netuid, rest) = NetUid::decode(rest)?;
    let (tao, rest) = TaoBalance::decode(rest)?;
    Ok((Event::BasketHoldingConverted(BasketHoldingConverted { hotkey, netuid, tao }), rest))
}

/// Reads the fields of `VotingPowerTrackingEnabled`.
fn read_120(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    Ok((Event::VotingPowerTrackingEnabled(VotingPowerTrackingEnabled { netuid }), rest))
}

/// Reads the fields of `VotingPowerTrackingDisableScheduled`.
fn read_121(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (disable_at_block, rest) = fixed::scalar::<u64>(rest)?;
    Ok((
        Event::VotingPowerTrackingDisableScheduled(VotingPowerTrackingDisableScheduled {
            netuid,
            disable_at_block,
        }),
        rest,
    ))
}

/// Reads the fields of `VotingPowerTrackingDisabled`.
fn read_122(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    Ok((Event::VotingPowerTrackingDisabled(VotingPowerTrackingDisabled { netuid }), rest))
}

/// Reads the fields of `VotingPowerEmaAlphaSet`.
fn read_123(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (alpha, rest) = fixed::scalar::<u64>(rest)?;
    Ok((Event::VotingPowerEmaAlphaSet(VotingPowerEmaAlphaSet { netuid, alpha }), rest))
}

/// Reads the fields of `SubnetLeaseDividendsDistributed`.
fn read_124(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (lease_id, rest) = fixed::scalar::<u32>(rest)?;
    let (contributor, rest) = AccountId32::decode(rest)?;
    let (alpha, rest) = AlphaBalance::decode(rest)?;
    Ok((
        Event::SubnetLeaseDividendsDistributed(SubnetLeaseDividendsDistributed {
            lease_id,
            contributor,
            alpha,
        }),
        rest,
    ))
}

/// Reads the fields of `AddStakeBurn`.
fn read_125(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (hotkey, rest) = AccountId32::decode(rest)?;
    let (amount, rest) = TaoBalance::decode(rest)?;
    let (alpha, rest) = AlphaBalance::decode(rest)?;
    Ok((Event::AddStakeBurn(AddStakeBurn { netuid, hotkey, amount, alpha }), rest))
}

/// Reads the fields of `NetworkDissolveCleanupCompleted`.
fn read_126(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    Ok((Event::NetworkDissolveCleanupCompleted(NetworkDissolveCleanupCompleted { netuid }), rest))
}

/// Reads the fields of `ColdkeySwapCleared`.
fn read_127(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (who, rest) = AccountId32::decode(rest)?;
    Ok((Event::ColdkeySwapCleared(ColdkeySwapCleared { who }), rest))
}
