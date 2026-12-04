//! The events of the `SafeMode` pallet.

use core::ptr::NonNull;

use c::slice::Slice;
use c::status::Status;
use runtime_interface::events::safe_mode::{self, Event};
use runtime_interface::registry::pallet_safe_mode::pallet::exit_reason::ExitReason;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

use crate::{decode, status};

/// The fixed C fields of the `Entered` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Entered {
    /// The `until` field of this event.
    pub until: u32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 36],
}

const _: () =
    assert!(size_of::<Entered>() == 40 && align_of::<Entered>() == 4, "the initialized payload");

/// The fixed C fields of the `Extended` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Extended {
    /// The `until` field of this event.
    pub until: u32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 36],
}

const _: () =
    assert!(size_of::<Extended>() == 40 && align_of::<Extended>() == 4, "the initialized payload");

/// The fixed C fields of the `Exited` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Exited {
    /// The `reason` field of this event.
    pub reason: ExitReason,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 39],
}

const _: () =
    assert!(size_of::<Exited>() == 40 && align_of::<Exited>() == 1, "the initialized payload");

/// The fixed C fields of the `DepositPlaced` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct DepositPlaced {
    /// The `account` field of this event.
    pub account: AccountId32,
    /// The `amount` field of this event.
    pub amount: TaoBalance,
}

const _: () = assert!(
    size_of::<DepositPlaced>() == 40 && align_of::<DepositPlaced>() == 8,
    "the initialized payload"
);

/// The fixed C fields of the `DepositReleased` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct DepositReleased {
    /// The `account` field of this event.
    pub account: AccountId32,
    /// The `amount` field of this event.
    pub amount: TaoBalance,
}

const _: () = assert!(
    size_of::<DepositReleased>() == 40 && align_of::<DepositReleased>() == 8,
    "the initialized payload"
);

/// The fixed C fields of the `DepositSlashed` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct DepositSlashed {
    /// The `account` field of this event.
    pub account: AccountId32,
    /// The `amount` field of this event.
    pub amount: TaoBalance,
}

const _: () = assert!(
    size_of::<DepositSlashed>() == 40 && align_of::<DepositSlashed>() == 8,
    "the initialized payload"
);

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `Entered` payload.
    pub entered: Entered,
    /// The `Extended` payload.
    pub extended: Extended,
    /// The `Exited` payload.
    pub exited: Exited,
    /// The `DepositPlaced` payload.
    pub deposit_placed: DepositPlaced,
    /// The `DepositReleased` payload.
    pub deposit_released: DepositReleased,
    /// The `DepositSlashed` payload.
    pub deposit_slashed: DepositSlashed,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; 40],
}

const _: () = assert!(
    size_of::<Payload>() == 40 && align_of::<Payload>() == 8,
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
    size_of::<EventRecord>() == 48
        && align_of::<EventRecord>() == 8
        && core::mem::offset_of!(EventRecord, value) == 8,
    "the tag and aligned payload"
);

impl From<Event> for EventRecord {
    fn from(event: Event) -> Self {
        let (kind, value) = match event {
            Event::Entered { until } => {
                (0, Payload { entered: Entered { until, padding: [0; 36] } })
            }
            Event::Extended { until } => {
                (1, Payload { extended: Extended { until, padding: [0; 36] } })
            }
            Event::Exited { reason } => {
                (2, Payload { exited: Exited { reason, padding: [0; 39] } })
            }
            Event::DepositPlaced { account, amount } => {
                (3, Payload { deposit_placed: DepositPlaced { account, amount } })
            }
            Event::DepositReleased { account, amount } => {
                (4, Payload { deposit_released: DepositReleased { account, amount } })
            }
            Event::DepositSlashed { account, amount } => {
                (5, Payload { deposit_slashed: DepositSlashed { account, amount } })
            }
            Event::CannotDeposit => (6, Payload { inactive: [0; 40] }),
            Event::CannotRelease => (7, Payload { inactive: [0; 40] }),
        };
        Self { kind, padding: [0; 7], value }
    }
}

/// Decodes the complete SCALE event of the `SafeMode` pallet.
///
/// # Safety
///
/// A non-null nonempty input is valid for a read. A non-null destination holds one writable
/// event.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_event_safe_mode_decode(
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
            safe_mode::decode(input).map(EventRecord::from)
        })
    }
}
