//! The events of the `Commitments` pallet.

use core::ptr::NonNull;

use c::slice::Slice;
use c::status::Status;
use runtime_interface::events::commitments::{self, Event};
use runtime_interface::registry::pallet_commitments::reveal_failure::RevealFailure;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::currency::alpha_balance::AlphaBalance;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use runtime_interface::registry::subtensor_runtime_common::mech_id::MechId;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

use crate::{decode, status};

/// The fixed C fields of the `Commitment` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Commitment {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `who` field of this event.
    pub who: AccountId32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 102],
}

const _: () = assert!(
    size_of::<Commitment>() == 136 && align_of::<Commitment>() == 2,
    "the initialized payload"
);

/// The fixed C fields of the `TimelockCommitment` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct TimelockCommitment {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `who` field of this event.
    pub who: AccountId32,
    /// The initialized bytes before `reveal_round`.
    pub padding_reveal_round: [u8; 6],
    /// The `reveal_round` field of this event.
    pub reveal_round: u64,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 88],
}

const _: () = assert!(
    size_of::<TimelockCommitment>() == 136 && align_of::<TimelockCommitment>() == 8,
    "the initialized payload"
);

/// The fixed C fields of the `CommitmentRevealed` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct CommitmentRevealed {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `who` field of this event.
    pub who: AccountId32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 102],
}

const _: () = assert!(
    size_of::<CommitmentRevealed>() == 136 && align_of::<CommitmentRevealed>() == 2,
    "the initialized payload"
);

/// The fixed C fields of the `CommitmentRevealFailed` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct CommitmentRevealFailed {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `who` field of this event.
    pub who: AccountId32,
    /// The initialized bytes before `reveal_round`.
    pub padding_reveal_round: [u8; 6],
    /// The `reveal_round` field of this event.
    pub reveal_round: u64,
    /// The `error` field of this event.
    pub error: RevealFailure,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 87],
}

const _: () = assert!(
    size_of::<CommitmentRevealFailed>() == 136 && align_of::<CommitmentRevealFailed>() == 8,
    "the initialized payload"
);

/// The fixed C fields of the `CommitmentBurned` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct CommitmentBurned {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `mecid` field of this event.
    pub mecid: MechId,
    /// The `channel` field of this event.
    pub channel: u8,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The initialized bytes before `tao`.
    pub padding_tao: [u8; 4],
    /// The `tao` field of this event.
    pub tao: TaoBalance,
    /// The `alpha_recycled` field of this event.
    pub alpha_recycled: AlphaBalance,
    /// The `new_price` field of this event.
    pub new_price: TaoBalance,
    /// The `seq` field of this event.
    pub seq: u64,
    /// The `content_hash` field of this event.
    pub content_hash: [u8; 32],
}

const _: () = assert!(
    size_of::<CommitmentBurned>() == 136 && align_of::<CommitmentBurned>() == 8,
    "the initialized payload"
);

/// The fixed C fields of the `ChannelCommitmentRevealed` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct ChannelCommitmentRevealed {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `mecid` field of this event.
    pub mecid: MechId,
    /// The `channel` field of this event.
    pub channel: u8,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 100],
}

const _: () = assert!(
    size_of::<ChannelCommitmentRevealed>() == 136 && align_of::<ChannelCommitmentRevealed>() == 2,
    "the initialized payload"
);

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `Commitment` payload.
    pub commitment: Commitment,
    /// The `TimelockCommitment` payload.
    pub timelock_commitment: TimelockCommitment,
    /// The `CommitmentRevealed` payload.
    pub commitment_revealed: CommitmentRevealed,
    /// The `CommitmentRevealFailed` payload.
    pub commitment_reveal_failed: CommitmentRevealFailed,
    /// The `CommitmentBurned` payload.
    pub commitment_burned: CommitmentBurned,
    /// The `ChannelCommitmentRevealed` payload.
    pub channel_commitment_revealed: ChannelCommitmentRevealed,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; 136],
}

const _: () = assert!(
    size_of::<Payload>() == 136 && align_of::<Payload>() == 8,
    "the shared storage of the alternatives"
);

/// The C representation of the tagged value.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct EventRecord {
    /// The SCALE variant index.
    pub kind: u8,
    /// The initialized bytes before the payload.
    pub padding: [u8; 7],
    /// The selected variant payload.
    pub value: Payload,
}

const _: () = assert!(
    size_of::<EventRecord>() == 144
        && align_of::<EventRecord>() == 8
        && core::mem::offset_of!(EventRecord, value) == 8,
    "the tag and aligned payload"
);

impl From<Event> for EventRecord {
    #[expect(
        clippy::too_many_lines,
        reason = "one arm for each runtime_interface::events::commitments::Event variant"
    )]
    fn from(event: Event) -> Self {
        let (kind, value) = match event {
            Event::Commitment { netuid, who } => {
                (0, Payload { commitment: Commitment { netuid, who, padding: [0; 102] } })
            }
            Event::TimelockCommitment { netuid, who, reveal_round } => (
                1,
                Payload {
                    timelock_commitment: TimelockCommitment {
                        netuid,
                        who,
                        padding_reveal_round: [0; 6],
                        reveal_round,
                        padding: [0; 88],
                    },
                },
            ),
            Event::CommitmentRevealed { netuid, who } => (
                2,
                Payload {
                    commitment_revealed: CommitmentRevealed { netuid, who, padding: [0; 102] },
                },
            ),
            Event::CommitmentRevealFailed { netuid, who, reveal_round, error } => (
                3,
                Payload {
                    commitment_reveal_failed: CommitmentRevealFailed {
                        netuid,
                        who,
                        padding_reveal_round: [0; 6],
                        reveal_round,
                        error,
                        padding: [0; 87],
                    },
                },
            ),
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
            } => (
                4,
                Payload {
                    commitment_burned: CommitmentBurned {
                        netuid,
                        mecid,
                        channel,
                        hotkey,
                        coldkey,
                        padding_tao: [0; 4],
                        tao,
                        alpha_recycled,
                        new_price,
                        seq,
                        content_hash,
                    },
                },
            ),
            Event::ChannelCommitmentRevealed { netuid, mecid, channel, hotkey } => (
                5,
                Payload {
                    channel_commitment_revealed: ChannelCommitmentRevealed {
                        netuid,
                        mecid,
                        channel,
                        hotkey,
                        padding: [0; 100],
                    },
                },
            ),
        };
        Self { kind, padding: [0; 7], value }
    }
}

/// Decodes the complete SCALE event of the `Commitments` pallet.
///
/// # Safety
///
/// A non-null nonempty input is valid for a read. A non-null destination holds one writable
/// event.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_event_commitments_decode(
    encoded: Slice,
    output_value: Option<NonNull<EventRecord>>,
) -> Status {
    // SAFETY: the caller lends the input and the writable event.
    status::from_result(unsafe { decode_output(encoded, output_value) })
}

/// Admits the destination and decodes the event.
///
/// # Safety
///
/// The caller lends the input and writable event.
unsafe fn decode_output(
    encoded: Slice,
    output_value: Option<NonNull<EventRecord>>,
) -> Result<(), Status> {
    // SAFETY: the caller lends the input and the writable event.
    unsafe {
        decode::read_layout(encoded, output_value, |input| {
            commitments::decode(input).map(EventRecord::from)
        })
    }
}
