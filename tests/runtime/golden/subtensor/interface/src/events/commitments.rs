//! The events of the `Commitments` pallet.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_commitments::reveal_failure::RevealFailure;
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::currency::alpha_balance::AlphaBalance;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use crate::registry::subtensor_runtime_common::mech_id::MechId;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The events of the `Commitments` pallet.
#[expect(
    clippy::large_enum_variant,
    reason = "crate::events::commitments::read returns the decoded variant without allocation"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// The upstream `Commitment` variant.
    Commitment {
        /// The `netuid` field of this event.
        netuid: NetUid,
        /// The `who` field of this event.
        who: AccountId32,
    },
    /// The upstream `TimelockCommitment` variant.
    TimelockCommitment {
        /// The `netuid` field of this event.
        netuid: NetUid,
        /// The `who` field of this event.
        who: AccountId32,
        /// The `reveal_round` field of this event.
        reveal_round: u64,
    },
    /// The upstream `CommitmentRevealed` variant.
    CommitmentRevealed {
        /// The `netuid` field of this event.
        netuid: NetUid,
        /// The `who` field of this event.
        who: AccountId32,
    },
    /// The upstream `CommitmentRevealFailed` variant.
    CommitmentRevealFailed {
        /// The `netuid` field of this event.
        netuid: NetUid,
        /// The `who` field of this event.
        who: AccountId32,
        /// The `reveal_round` field of this event.
        reveal_round: u64,
        /// The `error` field of this event.
        error: RevealFailure,
    },
    /// The upstream `CommitmentBurned` variant.
    CommitmentBurned {
        /// The `netuid` field of this event.
        netuid: NetUid,
        /// The `mecid` field of this event.
        mecid: MechId,
        /// The `channel` field of this event.
        channel: u8,
        /// The `hotkey` field of this event.
        hotkey: AccountId32,
        /// The `coldkey` field of this event.
        coldkey: AccountId32,
        /// The `tao` field of this event.
        tao: TaoBalance,
        /// The `alpha_recycled` field of this event.
        alpha_recycled: AlphaBalance,
        /// The `new_price` field of this event.
        new_price: TaoBalance,
        /// The `seq` field of this event.
        seq: u64,
        /// The `content_hash` field of this event.
        content_hash: [u8; 32],
    },
    /// The upstream `ChannelCommitmentRevealed` variant.
    ChannelCommitmentRevealed {
        /// The `netuid` field of this event.
        netuid: NetUid,
        /// The `mecid` field of this event.
        mecid: MechId,
        /// The `channel` field of this event.
        channel: u8,
        /// The `hotkey` field of this event.
        hotkey: AccountId32,
    },
}

/// Decodes the complete SCALE event.
pub fn decode(encoded: &[u8]) -> Result<Event, DecodeError> {
    fixed::complete(encoded, read)
}

/// Reads the tagged value at the front of the encoding.
pub fn read(input: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => read_0(rest),
        1 => read_1(rest),
        2 => read_2(rest),
        3 => read_3(rest),
        4 => read_4(rest),
        5 => read_5(rest),
        _ => Err(DecodeError::InvalidTag),
    }
}

/// Reads the fields of `Commitment`.
fn read_0(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (who, rest) = AccountId32::decode(rest)?;
    Ok((Event::Commitment { netuid, who }, rest))
}

/// Reads the fields of `TimelockCommitment`.
fn read_1(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (who, rest) = AccountId32::decode(rest)?;
    let (reveal_round, rest) = fixed::scalar::<u64>(rest)?;
    Ok((Event::TimelockCommitment { netuid, who, reveal_round }, rest))
}

/// Reads the fields of `CommitmentRevealed`.
fn read_2(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (who, rest) = AccountId32::decode(rest)?;
    Ok((Event::CommitmentRevealed { netuid, who }, rest))
}

/// Reads the fields of `CommitmentRevealFailed`.
fn read_3(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (who, rest) = AccountId32::decode(rest)?;
    let (reveal_round, rest) = fixed::scalar::<u64>(rest)?;
    let (error, rest) = RevealFailure::read(rest)?;
    Ok((Event::CommitmentRevealFailed { netuid, who, reveal_round, error }, rest))
}

/// Reads the fields of `CommitmentBurned`.
fn read_4(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (mecid, rest) = MechId::decode(rest)?;
    let (channel, rest) = fixed::scalar::<u8>(rest)?;
    let (hotkey, rest) = AccountId32::decode(rest)?;
    let (coldkey, rest) = AccountId32::decode(rest)?;
    let (tao, rest) = TaoBalance::decode(rest)?;
    let (alpha_recycled, rest) = AlphaBalance::decode(rest)?;
    let (new_price, rest) = TaoBalance::decode(rest)?;
    let (seq, rest) = fixed::scalar::<u64>(rest)?;
    let (content_hash, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 32])?;
    Ok((
        Event::CommitmentBurned {
            netuid,
            mecid,
            channel,
            hotkey,
            coldkey,
            tao,
            alpha_recycled,
            new_price,
            seq,
            content_hash,
        },
        rest,
    ))
}

/// Reads the fields of `ChannelCommitmentRevealed`.
fn read_5(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (mecid, rest) = MechId::decode(rest)?;
    let (channel, rest) = fixed::scalar::<u8>(rest)?;
    let (hotkey, rest) = AccountId32::decode(rest)?;
    Ok((Event::ChannelCommitmentRevealed { netuid, mecid, channel, hotkey }, rest))
}
