//! The events of the `EVM` pallet.

use core::ptr::NonNull;

use c::slice::Slice;
use c::status::Status;
use runtime_interface::events::evm::{self, Event};
use runtime_interface::registry::primitive_types::h160;

use crate::registry::ethereum::log::LogRecord;
use crate::{decode, status};

/// The fixed C fields of the `Log` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Log {
    /// The `log` field of this event.
    pub log: LogRecord,
}

const _: () = assert!(
    size_of::<Log>() == if size_of::<usize>() == 4 { 60 } else { 104 }
        && align_of::<Log>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

/// The fixed C fields of the `Created` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Created {
    /// The `address` field of this event.
    pub address: h160::H160,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 40 } else { 84 }],
}

const _: () = assert!(
    size_of::<Created>() == if size_of::<usize>() == 4 { 60 } else { 104 }
        && align_of::<Created>() == 1,
    "the initialized payload"
);

/// The fixed C fields of the `CreatedFailed` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct CreatedFailed {
    /// The `address` field of this event.
    pub address: h160::H160,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 40 } else { 84 }],
}

const _: () = assert!(
    size_of::<CreatedFailed>() == if size_of::<usize>() == 4 { 60 } else { 104 }
        && align_of::<CreatedFailed>() == 1,
    "the initialized payload"
);

/// The fixed C fields of the `Executed` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Executed {
    /// The `address` field of this event.
    pub address: h160::H160,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 40 } else { 84 }],
}

const _: () = assert!(
    size_of::<Executed>() == if size_of::<usize>() == 4 { 60 } else { 104 }
        && align_of::<Executed>() == 1,
    "the initialized payload"
);

/// The fixed C fields of the `ExecutedFailed` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct ExecutedFailed {
    /// The `address` field of this event.
    pub address: h160::H160,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 40 } else { 84 }],
}

const _: () = assert!(
    size_of::<ExecutedFailed>() == if size_of::<usize>() == 4 { 60 } else { 104 }
        && align_of::<ExecutedFailed>() == 1,
    "the initialized payload"
);

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `Log` payload.
    pub log: Log,
    /// The `Created` payload.
    pub created: Created,
    /// The `CreatedFailed` payload.
    pub created_failed: CreatedFailed,
    /// The `Executed` payload.
    pub executed: Executed,
    /// The `ExecutedFailed` payload.
    pub executed_failed: ExecutedFailed,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; if size_of::<usize>() == 4 { 60 } else { 104 }],
}

const _: () = assert!(
    size_of::<Payload>() == if size_of::<usize>() == 4 { 60 } else { 104 }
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
    size_of::<EventRecord>() == if size_of::<usize>() == 4 { 64 } else { 112 }
        && align_of::<EventRecord>() == if size_of::<usize>() == 4 { 4 } else { 8 }
        && core::mem::offset_of!(EventRecord, value) == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the tag and aligned payload"
);

impl From<Event<'_>> for EventRecord {
    fn from(event: Event<'_>) -> Self {
        let (kind, value) = match event {
            Event::Log { log } => (0, Payload { log: Log { log: LogRecord::from(log) } }),
            Event::Created { address } => (
                1,
                Payload {
                    created: Created {
                        address,
                        padding: [0; if size_of::<usize>() == 4 { 40 } else { 84 }],
                    },
                },
            ),
            Event::CreatedFailed { address } => (
                2,
                Payload {
                    created_failed: CreatedFailed {
                        address,
                        padding: [0; if size_of::<usize>() == 4 { 40 } else { 84 }],
                    },
                },
            ),
            Event::Executed { address } => (
                3,
                Payload {
                    executed: Executed {
                        address,
                        padding: [0; if size_of::<usize>() == 4 { 40 } else { 84 }],
                    },
                },
            ),
            Event::ExecutedFailed { address } => (
                4,
                Payload {
                    executed_failed: ExecutedFailed {
                        address,
                        padding: [0; if size_of::<usize>() == 4 { 40 } else { 84 }],
                    },
                },
            ),
        };
        Self { kind, padding: [0; if size_of::<usize>() == 4 { 3 } else { 7 }], value }
    }
}

/// Decodes the complete SCALE event of the `EVM` pallet.
///
/// # Safety
///
/// A non-null nonempty input is valid for a read. A non-null destination holds one writable
/// event.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_event_evm_decode(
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
            evm::decode(input).map(EventRecord::from)
        })
    }
}
