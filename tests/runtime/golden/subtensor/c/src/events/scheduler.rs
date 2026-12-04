//! The events of the `Scheduler` pallet.

use core::ptr::NonNull;

use c::slice::Slice;
use c::status::Status;
use runtime_interface::events::scheduler::{self, Event};

use crate::registry::variants::pallet_scheduler_pallet_event_dispatched_id::OptionKindRecord;
use crate::registry::variants::pallet_subtensor_pallet_event_view_sudid::ResultKindRecord;
use crate::{decode, status};

/// The fixed C fields of the `Scheduled` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Scheduled {
    /// The `when` field of this event.
    pub when: u32,
    /// The `index` field of this event.
    pub index: u32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 44],
}

const _: () = assert!(
    size_of::<Scheduled>() == 52 && align_of::<Scheduled>() == 4,
    "the initialized payload"
);

/// The fixed C fields of the `Canceled` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Canceled {
    /// The `when` field of this event.
    pub when: u32,
    /// The `index` field of this event.
    pub index: u32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 44],
}

const _: () =
    assert!(size_of::<Canceled>() == 52 && align_of::<Canceled>() == 4, "the initialized payload");

/// The fixed C fields of the `Dispatched` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Dispatched {
    /// The `task` field of this event.
    pub task: [u32; 2],
    /// The `id` field of this event.
    pub id: OptionKindRecord,
    /// The `result` field of this event.
    pub result: ResultKindRecord,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 4],
}

const _: () = assert!(
    size_of::<Dispatched>() == 52 && align_of::<Dispatched>() == 4,
    "the initialized payload"
);

/// The fixed C fields of the `RetrySet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct RetrySet {
    /// The `task` field of this event.
    pub task: [u32; 2],
    /// The `id` field of this event.
    pub id: OptionKindRecord,
    /// The initialized bytes before `period`.
    pub padding_period: [u8; 3],
    /// The `period` field of this event.
    pub period: u32,
    /// The `retries` field of this event.
    pub retries: u8,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 3],
}

const _: () =
    assert!(size_of::<RetrySet>() == 52 && align_of::<RetrySet>() == 4, "the initialized payload");

/// The fixed C fields of the `RetryCancelled` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct RetryCancelled {
    /// The `task` field of this event.
    pub task: [u32; 2],
    /// The `id` field of this event.
    pub id: OptionKindRecord,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 11],
}

const _: () = assert!(
    size_of::<RetryCancelled>() == 52 && align_of::<RetryCancelled>() == 4,
    "the initialized payload"
);

/// The fixed C fields of the `CallUnavailable` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct CallUnavailable {
    /// The `task` field of this event.
    pub task: [u32; 2],
    /// The `id` field of this event.
    pub id: OptionKindRecord,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 11],
}

const _: () = assert!(
    size_of::<CallUnavailable>() == 52 && align_of::<CallUnavailable>() == 4,
    "the initialized payload"
);

/// The fixed C fields of the `PeriodicFailed` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct PeriodicFailed {
    /// The `task` field of this event.
    pub task: [u32; 2],
    /// The `id` field of this event.
    pub id: OptionKindRecord,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 11],
}

const _: () = assert!(
    size_of::<PeriodicFailed>() == 52 && align_of::<PeriodicFailed>() == 4,
    "the initialized payload"
);

/// The fixed C fields of the `RetryFailed` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct RetryFailed {
    /// The `task` field of this event.
    pub task: [u32; 2],
    /// The `id` field of this event.
    pub id: OptionKindRecord,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 11],
}

const _: () = assert!(
    size_of::<RetryFailed>() == 52 && align_of::<RetryFailed>() == 4,
    "the initialized payload"
);

/// The fixed C fields of the `PermanentlyOverweight` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct PermanentlyOverweight {
    /// The `task` field of this event.
    pub task: [u32; 2],
    /// The `id` field of this event.
    pub id: OptionKindRecord,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 11],
}

const _: () = assert!(
    size_of::<PermanentlyOverweight>() == 52 && align_of::<PermanentlyOverweight>() == 4,
    "the initialized payload"
);

/// The fixed C fields of the `AgendaIncomplete` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct AgendaIncomplete {
    /// The `when` field of this event.
    pub when: u32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 48],
}

const _: () = assert!(
    size_of::<AgendaIncomplete>() == 52 && align_of::<AgendaIncomplete>() == 4,
    "the initialized payload"
);

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `Scheduled` payload.
    pub scheduled: Scheduled,
    /// The `Canceled` payload.
    pub canceled: Canceled,
    /// The `Dispatched` payload.
    pub dispatched: Dispatched,
    /// The `RetrySet` payload.
    pub retry_set: RetrySet,
    /// The `RetryCancelled` payload.
    pub retry_cancelled: RetryCancelled,
    /// The `CallUnavailable` payload.
    pub call_unavailable: CallUnavailable,
    /// The `PeriodicFailed` payload.
    pub periodic_failed: PeriodicFailed,
    /// The `RetryFailed` payload.
    pub retry_failed: RetryFailed,
    /// The `PermanentlyOverweight` payload.
    pub permanently_overweight: PermanentlyOverweight,
    /// The `AgendaIncomplete` payload.
    pub agenda_incomplete: AgendaIncomplete,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; 52],
}

const _: () = assert!(
    size_of::<Payload>() == 52 && align_of::<Payload>() == 4,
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
    size_of::<EventRecord>() == 56
        && align_of::<EventRecord>() == 4
        && core::mem::offset_of!(EventRecord, value) == 4,
    "the tag and aligned payload"
);

impl From<Event> for EventRecord {
    #[expect(
        clippy::too_many_lines,
        reason = "one arm for each runtime_interface::events::scheduler::Event variant"
    )]
    fn from(event: Event) -> Self {
        let (kind, value) = match event {
            Event::Scheduled { when, index } => {
                (0, Payload { scheduled: Scheduled { when, index, padding: [0; 44] } })
            }
            Event::Canceled { when, index } => {
                (1, Payload { canceled: Canceled { when, index, padding: [0; 44] } })
            }
            Event::Dispatched { task, id, result } => (
                2,
                Payload {
                    dispatched: Dispatched {
                        task,
                        id: OptionKindRecord::from(id),
                        result: ResultKindRecord::from(result),
                        padding: [0; 4],
                    },
                },
            ),
            Event::RetrySet { task, id, period, retries } => (
                3,
                Payload {
                    retry_set: RetrySet {
                        task,
                        id: OptionKindRecord::from(id),
                        padding_period: [0; 3],
                        period,
                        retries,
                        padding: [0; 3],
                    },
                },
            ),
            Event::RetryCancelled { task, id } => (
                4,
                Payload {
                    retry_cancelled: RetryCancelled {
                        task,
                        id: OptionKindRecord::from(id),
                        padding: [0; 11],
                    },
                },
            ),
            Event::CallUnavailable { task, id } => (
                5,
                Payload {
                    call_unavailable: CallUnavailable {
                        task,
                        id: OptionKindRecord::from(id),
                        padding: [0; 11],
                    },
                },
            ),
            Event::PeriodicFailed { task, id } => (
                6,
                Payload {
                    periodic_failed: PeriodicFailed {
                        task,
                        id: OptionKindRecord::from(id),
                        padding: [0; 11],
                    },
                },
            ),
            Event::RetryFailed { task, id } => (
                7,
                Payload {
                    retry_failed: RetryFailed {
                        task,
                        id: OptionKindRecord::from(id),
                        padding: [0; 11],
                    },
                },
            ),
            Event::PermanentlyOverweight { task, id } => (
                8,
                Payload {
                    permanently_overweight: PermanentlyOverweight {
                        task,
                        id: OptionKindRecord::from(id),
                        padding: [0; 11],
                    },
                },
            ),
            Event::AgendaIncomplete { when } => {
                (9, Payload { agenda_incomplete: AgendaIncomplete { when, padding: [0; 48] } })
            }
        };
        Self { kind, padding: [0; 3], value }
    }
}

/// Decodes the complete SCALE event of the `Scheduler` pallet.
///
/// # Safety
///
/// A non-null nonempty input is valid for a read. A non-null destination holds one writable
/// event.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_event_scheduler_decode(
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
            scheduler::decode(input).map(EventRecord::from)
        })
    }
}
