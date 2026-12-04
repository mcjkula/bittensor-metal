//! The events of the `Grandpa` pallet.

use core::ptr::NonNull;

use c::slice::Slice;
use c::status::Status;
use runtime_interface::events::grandpa::{self, Event};

use crate::sequence::Cursor;
use crate::{decode, status};

/// The fixed C fields of the `NewAuthorities` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct NewAuthorities {
    /// The `authority_set` field of this event.
    pub authority_set: Cursor<35>,
}

const _: () = assert!(
    size_of::<NewAuthorities>() == if size_of::<usize>() == 4 { 20 } else { 40 }
        && align_of::<NewAuthorities>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `NewAuthorities` payload.
    pub new_authorities: NewAuthorities,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; if size_of::<usize>() == 4 { 20 } else { 40 }],
}

const _: () = assert!(
    size_of::<Payload>() == if size_of::<usize>() == 4 { 20 } else { 40 }
        && align_of::<Payload>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the shared storage of the alternatives"
);

/// The C representation of the tagged value.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct EventRecord {
    /// The SCALE variant index.
    pub kind: u8,
    /// The initialized bytes before the payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 3 } else { 7 }],
    /// The selected variant payload.
    pub value: Payload,
}

const _: () = assert!(
    size_of::<EventRecord>() == if size_of::<usize>() == 4 { 24 } else { 48 }
        && align_of::<EventRecord>() == if size_of::<usize>() == 4 { 4 } else { 8 }
        && core::mem::offset_of!(EventRecord, value) == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the tag and aligned payload"
);

impl From<Event<'_>> for EventRecord {
    fn from(event: Event<'_>) -> Self {
        let (kind, value) = match event {
            Event::NewAuthorities { authority_set } => (
                0,
                Payload {
                    new_authorities: NewAuthorities {
                        authority_set: Cursor::<35>::start_counted(&authority_set.remaining()),
                    },
                },
            ),
            Event::Paused => {
                (1, Payload { inactive: [0; if size_of::<usize>() == 4 { 20 } else { 40 }] })
            }
            Event::Resumed => {
                (2, Payload { inactive: [0; if size_of::<usize>() == 4 { 20 } else { 40 }] })
            }
        };
        Self { kind, padding: [0; if size_of::<usize>() == 4 { 3 } else { 7 }], value }
    }
}

/// Decodes the complete SCALE event of the `Grandpa` pallet.
///
/// # Safety
///
/// A non-null nonempty input is valid for a read. A non-null destination holds one writable
/// event.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_event_grandpa_decode(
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
            grandpa::decode(input).map(EventRecord::from)
        })
    }
}
