//! The events of the `Utility` pallet.

use core::ptr::NonNull;

use c::slice::Slice;
use c::status::Status;
use runtime_interface::events::utility::{self, Event};

use crate::registry::sp_runtime::dispatch_error::DispatchErrorRecord;
use crate::registry::variants::pallet_subtensor_pallet_event_view_sudid::ResultKindRecord;
use crate::{decode, status};

/// The fixed C fields of the `BatchInterrupted` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct BatchInterrupted {
    /// The `index` field of this event.
    pub index: u32,
    /// The `error` field of this event.
    pub error: DispatchErrorRecord,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 2],
}

const _: () = assert!(
    size_of::<BatchInterrupted>() == 12 && align_of::<BatchInterrupted>() == 4,
    "the initialized payload"
);

/// The fixed C fields of the `ItemFailed` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct ItemFailed {
    /// The `error` field of this event.
    pub error: DispatchErrorRecord,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 6],
}

const _: () = assert!(
    size_of::<ItemFailed>() == 12 && align_of::<ItemFailed>() == 1,
    "the initialized payload"
);

/// The fixed C fields of the `DispatchedAs` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct DispatchedAs {
    /// The `result` field of this event.
    pub result: ResultKindRecord,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 5],
}

const _: () = assert!(
    size_of::<DispatchedAs>() == 12 && align_of::<DispatchedAs>() == 1,
    "the initialized payload"
);

/// The fixed C fields of the `IfElseFallbackCalled` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct IfElseFallbackCalled {
    /// The `main_error` field of this event.
    pub main_error: DispatchErrorRecord,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 6],
}

const _: () = assert!(
    size_of::<IfElseFallbackCalled>() == 12 && align_of::<IfElseFallbackCalled>() == 1,
    "the initialized payload"
);

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `BatchInterrupted` payload.
    pub batch_interrupted: BatchInterrupted,
    /// The `ItemFailed` payload.
    pub item_failed: ItemFailed,
    /// The `DispatchedAs` payload.
    pub dispatched_as: DispatchedAs,
    /// The `IfElseFallbackCalled` payload.
    pub if_else_fallback_called: IfElseFallbackCalled,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; 12],
}

const _: () = assert!(
    size_of::<Payload>() == 12 && align_of::<Payload>() == 4,
    "the shared storage of the alternatives"
);

/// The C representation of the tagged value.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct EventRecord {
    /// The SCALE variant index.
    pub kind: u8,
    /// The initialized bytes before the payload.
    pub padding: [u8; 3],
    /// The selected variant payload.
    pub value: Payload,
}

const _: () = assert!(
    size_of::<EventRecord>() == 16
        && align_of::<EventRecord>() == 4
        && core::mem::offset_of!(EventRecord, value) == 4,
    "the tag and aligned payload"
);

impl From<Event> for EventRecord {
    fn from(event: Event) -> Self {
        let (kind, value) = match event {
            Event::BatchInterrupted { index, error } => (
                0,
                Payload {
                    batch_interrupted: BatchInterrupted {
                        index,
                        error: DispatchErrorRecord::from(error),
                        padding: [0; 2],
                    },
                },
            ),
            Event::BatchCompleted => (1, Payload { inactive: [0; 12] }),
            Event::BatchCompletedWithErrors => (2, Payload { inactive: [0; 12] }),
            Event::ItemCompleted => (3, Payload { inactive: [0; 12] }),
            Event::ItemFailed { error } => (
                4,
                Payload {
                    item_failed: ItemFailed {
                        error: DispatchErrorRecord::from(error),
                        padding: [0; 6],
                    },
                },
            ),
            Event::DispatchedAs { result } => (
                5,
                Payload {
                    dispatched_as: DispatchedAs {
                        result: ResultKindRecord::from(result),
                        padding: [0; 5],
                    },
                },
            ),
            Event::IfElseMainSuccess => (6, Payload { inactive: [0; 12] }),
            Event::IfElseFallbackCalled { main_error } => (
                7,
                Payload {
                    if_else_fallback_called: IfElseFallbackCalled {
                        main_error: DispatchErrorRecord::from(main_error),
                        padding: [0; 6],
                    },
                },
            ),
        };
        Self { kind, padding: [0; 3], value }
    }
}

/// Decodes the complete SCALE event of the `Utility` pallet.
///
/// # Safety
///
/// A non-null nonempty input is valid for a read. A non-null destination holds one writable
/// event.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_event_utility_decode(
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
            utility::decode(input).map(EventRecord::from)
        })
    }
}
