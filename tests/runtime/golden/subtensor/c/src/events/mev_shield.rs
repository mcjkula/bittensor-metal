//! The events of the `MevShield` pallet.

use core::ptr::NonNull;

use c::slice::Slice;
use c::status::Status;
use runtime_interface::events::mev_shield::{self, Event};

use crate::events::mev_shield::alternatives_0::{
    EncryptedSubmitted, ExtrinsicDecodeFailed, ExtrinsicDispatchFailed, ExtrinsicDispatched,
    ExtrinsicExpired, ExtrinsicLifetimeSet, ExtrinsicPostponed, ExtrinsicStored,
    MaxPendingExtrinsicsNumberSet, OnInitializeWeightSet,
};
use crate::events::mev_shield::alternatives_1::{ExtrinsicWeightExceeded, MaxExtrinsicWeightSet};
use crate::registry::sp_runtime::dispatch_error::DispatchErrorRecord;
use crate::{decode, status};

mod alternatives_0;
mod alternatives_1;

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
union Payload {
    /// The `EncryptedSubmitted` payload.
    encrypted_submitted: EncryptedSubmitted,
    /// The `ExtrinsicStored` payload.
    extrinsic_stored: ExtrinsicStored,
    /// The `ExtrinsicDecodeFailed` payload.
    extrinsic_decode_failed: ExtrinsicDecodeFailed,
    /// The `ExtrinsicDispatchFailed` payload.
    extrinsic_dispatch_failed: ExtrinsicDispatchFailed,
    /// The `ExtrinsicDispatched` payload.
    extrinsic_dispatched: ExtrinsicDispatched,
    /// The `ExtrinsicExpired` payload.
    extrinsic_expired: ExtrinsicExpired,
    /// The `ExtrinsicPostponed` payload.
    extrinsic_postponed: ExtrinsicPostponed,
    /// The `MaxPendingExtrinsicsNumberSet` payload.
    max_pending_extrinsics_number_set: MaxPendingExtrinsicsNumberSet,
    /// The `OnInitializeWeightSet` payload.
    on_initialize_weight_set: OnInitializeWeightSet,
    /// The `ExtrinsicLifetimeSet` payload.
    extrinsic_lifetime_set: ExtrinsicLifetimeSet,
    /// The `MaxExtrinsicWeightSet` payload.
    max_extrinsic_weight_set: MaxExtrinsicWeightSet,
    /// The `ExtrinsicWeightExceeded` payload.
    extrinsic_weight_exceeded: ExtrinsicWeightExceeded,
    /// The initialized storage for the fieldless variants.
    inactive: [u8; 64],
}

const _: () = assert!(
    size_of::<Payload>() == 64 && align_of::<Payload>() == 8,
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
    size_of::<EventRecord>() == 72
        && align_of::<EventRecord>() == 8
        && core::mem::offset_of!(EventRecord, value) == 8,
    "the tag and aligned payload"
);

impl From<Event> for EventRecord {
    fn from(event: Event) -> Self {
        let (kind, value) = match event {
            Event::EncryptedSubmitted { id, who } => {
                (0, Payload { encrypted_submitted: EncryptedSubmitted { id, who } })
            }
            Event::ExtrinsicStored { index, who } => {
                (1, Payload { extrinsic_stored: ExtrinsicStored { index, who, padding: [0; 28] } })
            }
            Event::ExtrinsicDecodeFailed { index } => (
                2,
                Payload {
                    extrinsic_decode_failed: ExtrinsicDecodeFailed { index, padding: [0; 60] },
                },
            ),
            Event::ExtrinsicDispatchFailed { index, error } => (
                3,
                Payload {
                    extrinsic_dispatch_failed: ExtrinsicDispatchFailed {
                        index,
                        error: DispatchErrorRecord::from(error),
                        padding: [0; 54],
                    },
                },
            ),
            Event::ExtrinsicDispatched { index } => (
                4,
                Payload { extrinsic_dispatched: ExtrinsicDispatched { index, padding: [0; 60] } },
            ),
            Event::ExtrinsicExpired { index } => {
                (5, Payload { extrinsic_expired: ExtrinsicExpired { index, padding: [0; 60] } })
            }
            Event::ExtrinsicPostponed { index } => {
                (6, Payload { extrinsic_postponed: ExtrinsicPostponed { index, padding: [0; 60] } })
            }
            Event::MaxPendingExtrinsicsNumberSet { value } => (
                7,
                Payload {
                    max_pending_extrinsics_number_set: MaxPendingExtrinsicsNumberSet {
                        value,
                        padding: [0; 60],
                    },
                },
            ),
            Event::OnInitializeWeightSet { value } => (
                8,
                Payload {
                    on_initialize_weight_set: OnInitializeWeightSet { value, padding: [0; 56] },
                },
            ),
            Event::ExtrinsicLifetimeSet { value } => (
                9,
                Payload {
                    extrinsic_lifetime_set: ExtrinsicLifetimeSet { value, padding: [0; 60] },
                },
            ),
            Event::MaxExtrinsicWeightSet { value } => (
                10,
                Payload {
                    max_extrinsic_weight_set: MaxExtrinsicWeightSet { value, padding: [0; 56] },
                },
            ),
            Event::ExtrinsicWeightExceeded { index } => (
                11,
                Payload {
                    extrinsic_weight_exceeded: ExtrinsicWeightExceeded { index, padding: [0; 60] },
                },
            ),
        };
        Self { kind, padding: [0; 7], value }
    }
}

/// Decodes the complete SCALE event of the `MevShield` pallet.
///
/// # Safety
///
/// A non-null nonempty input is valid for a read. A non-null destination holds one writable
/// event.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_event_mev_shield_decode(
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
            mev_shield::decode(input).map(EventRecord::from)
        })
    }
}
