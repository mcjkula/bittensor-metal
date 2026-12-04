//! The type `pallet_scheduler.Scheduled`.

use runtime_interface::registry::pallet_scheduler::scheduled::Scheduled;

use crate::registry::frame_support::preimages::bounded::BoundedRecord;
use crate::registry::node_subtensor_runtime::origin_caller::OriginCallerRecord;
use crate::registry::variants::{
    pallet_scheduler_pallet_event_dispatched_id, pallet_scheduler_scheduled_maybe_periodic,
};

/// The fixed C fields of the `ScheduledRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct ScheduledRecord {
    /// The `maybe_id` field of this event.
    pub maybe_id: pallet_scheduler_pallet_event_dispatched_id::OptionKindRecord,
    /// The `priority` field of this event.
    pub priority: u8,
    /// The initialized bytes before `call`.
    pub padding_call: [u8; if size_of::<usize>() == 4 { 2 } else { 6 }],
    /// The `call` field of this event.
    pub call: BoundedRecord,
    /// The `maybe_periodic` field of this event.
    pub maybe_periodic: pallet_scheduler_scheduled_maybe_periodic::OptionKindRecord,
    /// The `origin` field of this event.
    pub origin: OriginCallerRecord,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 2],
}

const _: () = assert!(
    size_of::<ScheduledRecord>() == if size_of::<usize>() == 4 { 124 } else { 136 }
        && align_of::<ScheduledRecord>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

impl From<Scheduled<'_>> for ScheduledRecord {
    fn from(decoded: Scheduled<'_>) -> Self {
        let Scheduled { maybe_id, priority, call, maybe_periodic, origin } = decoded;
        Self {
            maybe_id: pallet_scheduler_pallet_event_dispatched_id::OptionKindRecord::from(maybe_id),
            priority,
            padding_call: [0; if size_of::<usize>() == 4 { 2 } else { 6 }],
            call: BoundedRecord::from(call),
            maybe_periodic: pallet_scheduler_scheduled_maybe_periodic::OptionKindRecord::from(
                maybe_periodic,
            ),
            origin: OriginCallerRecord::from(origin),
            padding: [0; 2],
        }
    }
}
