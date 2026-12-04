//! The events of the `Balances` pallet.

use core::ptr::NonNull;

use c::slice::Slice;
use c::status::Status;
use runtime_interface::events::balances::{self, Event};

use crate::events::balances::alternatives_0::{
    BalanceSet, Deposit, DustLost, Endowed, ReserveRepatriated, Reserved, Slashed, Transfer,
    Unreserved, Withdraw,
};
use crate::events::balances::alternatives_1::{
    Burned, Frozen, Issued, Locked, Minted, Rescinded, Restored, Suspended, Unlocked, Upgraded,
};
use crate::events::balances::alternatives_2::{Thawed, TotalIssuanceForced};
use crate::{decode, status};

mod alternatives_0;
mod alternatives_1;
mod alternatives_2;

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
union Payload {
    /// The `Endowed` payload.
    endowed: Endowed,
    /// The `DustLost` payload.
    dust_lost: DustLost,
    /// The `Transfer` payload.
    transfer: Transfer,
    /// The `BalanceSet` payload.
    balance_set: BalanceSet,
    /// The `Reserved` payload.
    reserved: Reserved,
    /// The `Unreserved` payload.
    unreserved: Unreserved,
    /// The `ReserveRepatriated` payload.
    reserve_repatriated: ReserveRepatriated,
    /// The `Deposit` payload.
    deposit: Deposit,
    /// The `Withdraw` payload.
    withdraw: Withdraw,
    /// The `Slashed` payload.
    slashed: Slashed,
    /// The `Minted` payload.
    minted: Minted,
    /// The `Burned` payload.
    burned: Burned,
    /// The `Suspended` payload.
    suspended: Suspended,
    /// The `Restored` payload.
    restored: Restored,
    /// The `Upgraded` payload.
    upgraded: Upgraded,
    /// The `Issued` payload.
    issued: Issued,
    /// The `Rescinded` payload.
    rescinded: Rescinded,
    /// The `Locked` payload.
    locked: Locked,
    /// The `Unlocked` payload.
    unlocked: Unlocked,
    /// The `Frozen` payload.
    frozen: Frozen,
    /// The `Thawed` payload.
    thawed: Thawed,
    /// The `TotalIssuanceForced` payload.
    total_issuance_forced: TotalIssuanceForced,
    /// The initialized storage for the fieldless variants.
    inactive: [u8; 80],
}

const _: () = assert!(
    size_of::<Payload>() == 80 && align_of::<Payload>() == 8,
    "the shared storage of the alternatives"
);

/// The C representation of the tagged value.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct EventRecord {
    /// The SCALE variant index.
    kind: u8,
    /// The initialized bytes before the payload.
    padding: [u8; 7],
    /// The selected variant payload.
    value: Payload,
}

const _: () = assert!(
    size_of::<EventRecord>() == 88
        && align_of::<EventRecord>() == 8
        && core::mem::offset_of!(EventRecord, value) == 8,
    "the tag and aligned payload"
);

impl From<Event> for EventRecord {
    #[expect(
        clippy::too_many_lines,
        reason = "one arm for each runtime_interface::events::balances::Event variant"
    )]
    fn from(event: Event) -> Self {
        let (kind, value) = match event {
            Event::Endowed { account, free_balance } => {
                (0, Payload { endowed: Endowed { account, free_balance, padding: [0; 40] } })
            }
            Event::DustLost { account, amount } => {
                (1, Payload { dust_lost: DustLost { account, amount, padding: [0; 40] } })
            }
            Event::Transfer { from, to, amount } => {
                (2, Payload { transfer: Transfer { from, to, amount, padding: [0; 8] } })
            }
            Event::BalanceSet { who, free } => {
                (3, Payload { balance_set: BalanceSet { who, free, padding: [0; 40] } })
            }
            Event::Reserved { who, amount } => {
                (4, Payload { reserved: Reserved { who, amount, padding: [0; 40] } })
            }
            Event::Unreserved { who, amount } => {
                (5, Payload { unreserved: Unreserved { who, amount, padding: [0; 40] } })
            }
            Event::ReserveRepatriated { from, to, amount, destination_status } => (
                6,
                Payload {
                    reserve_repatriated: ReserveRepatriated {
                        from,
                        to,
                        amount,
                        destination_status,
                        padding: [0; 7],
                    },
                },
            ),
            Event::Deposit { who, amount } => {
                (7, Payload { deposit: Deposit { who, amount, padding: [0; 40] } })
            }
            Event::Withdraw { who, amount } => {
                (8, Payload { withdraw: Withdraw { who, amount, padding: [0; 40] } })
            }
            Event::Slashed { who, amount } => {
                (9, Payload { slashed: Slashed { who, amount, padding: [0; 40] } })
            }
            Event::Minted { who, amount } => {
                (10, Payload { minted: Minted { who, amount, padding: [0; 40] } })
            }
            Event::Burned { who, amount } => {
                (11, Payload { burned: Burned { who, amount, padding: [0; 40] } })
            }
            Event::Suspended { who, amount } => {
                (12, Payload { suspended: Suspended { who, amount, padding: [0; 40] } })
            }
            Event::Restored { who, amount } => {
                (13, Payload { restored: Restored { who, amount, padding: [0; 40] } })
            }
            Event::Upgraded { who } => {
                (14, Payload { upgraded: Upgraded { who, padding: [0; 48] } })
            }
            Event::Issued { amount } => {
                (15, Payload { issued: Issued { amount, padding: [0; 72] } })
            }
            Event::Rescinded { amount } => {
                (16, Payload { rescinded: Rescinded { amount, padding: [0; 72] } })
            }
            Event::Locked { who, amount } => {
                (17, Payload { locked: Locked { who, amount, padding: [0; 40] } })
            }
            Event::Unlocked { who, amount } => {
                (18, Payload { unlocked: Unlocked { who, amount, padding: [0; 40] } })
            }
            Event::Frozen { who, amount } => {
                (19, Payload { frozen: Frozen { who, amount, padding: [0; 40] } })
            }
            Event::Thawed { who, amount } => {
                (20, Payload { thawed: Thawed { who, amount, padding: [0; 40] } })
            }
            Event::TotalIssuanceForced { old, new } => (
                21,
                Payload {
                    total_issuance_forced: TotalIssuanceForced { old, new, padding: [0; 64] },
                },
            ),
        };
        Self { kind, padding: [0; 7], value }
    }
}

/// Decodes the complete SCALE event of the `Balances` pallet.
///
/// # Safety
///
/// A non-null nonempty input is valid for a read. A non-null destination holds one writable
/// event.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_event_balances_decode(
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
            balances::decode(input).map(EventRecord::from)
        })
    }
}
