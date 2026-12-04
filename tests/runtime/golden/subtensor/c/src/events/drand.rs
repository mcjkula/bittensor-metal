//! The events of the `Drand` pallet.

use core::ptr::NonNull;

use c::slice::Slice;
use c::status::Status;
use runtime_interface::events::drand::{self, Event};

use crate::sequence::Cursor;
use crate::{decode, status};

/// The fixed C fields of the `NewPulse` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct NewPulse {
    /// The `rounds` field of this event.
    pub rounds: Cursor<64>,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 4 } else { 0 }],
}

const _: () = assert!(
    size_of::<NewPulse>() == if size_of::<usize>() == 4 { 24 } else { 40 }
        && align_of::<NewPulse>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

/// The fixed C fields of the `SetOldestStoredRound` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct SetOldestStoredRound {
    /// The `value` field of this event.
    pub value: u64,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 16 } else { 32 }],
}

const _: () = assert!(
    size_of::<SetOldestStoredRound>() == if size_of::<usize>() == 4 { 24 } else { 40 }
        && align_of::<SetOldestStoredRound>() == 8,
    "the initialized payload"
);

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `NewPulse` payload.
    pub new_pulse: NewPulse,
    /// The `SetOldestStoredRound` payload.
    pub set_oldest_stored_round: SetOldestStoredRound,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; if size_of::<usize>() == 4 { 24 } else { 40 }],
}

const _: () = assert!(
    size_of::<Payload>() == if size_of::<usize>() == 4 { 24 } else { 40 }
        && align_of::<Payload>() == 8,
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
    size_of::<EventRecord>() == if size_of::<usize>() == 4 { 32 } else { 48 }
        && align_of::<EventRecord>() == 8
        && core::mem::offset_of!(EventRecord, value) == 8,
    "the tag and aligned payload"
);

impl From<Event<'_>> for EventRecord {
    fn from(event: Event<'_>) -> Self {
        let (kind, value) = match event {
            Event::BeaconConfigChanged => {
                (0, Payload { inactive: [0; if size_of::<usize>() == 4 { 24 } else { 40 }] })
            }
            Event::NewPulse { rounds } => (
                1,
                Payload {
                    new_pulse: NewPulse {
                        rounds: Cursor::<64>::start_counted(&rounds.remaining()),
                        padding: [0; if size_of::<usize>() == 4 { 4 } else { 0 }],
                    },
                },
            ),
            Event::SetOldestStoredRound { value } => (
                2,
                Payload {
                    set_oldest_stored_round: SetOldestStoredRound {
                        value,
                        padding: [0; if size_of::<usize>() == 4 { 16 } else { 32 }],
                    },
                },
            ),
        };
        Self { kind, padding: [0; 7], value }
    }
}

/// Decodes the complete SCALE event of the `Drand` pallet.
///
/// # Safety
///
/// A non-null nonempty input is valid for a read. A non-null destination holds one writable
/// event.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_event_drand_decode(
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
            drand::decode(input).map(EventRecord::from)
        })
    }
}
