//! The type `pallet_preimage.RequestStatus`.

use runtime_interface::registry::pallet_preimage::request_status::RequestStatus;
use runtime_interface::registry::tuples::account_id32_hold_consideration::Tuple;

use crate::registry::variants::{
    pallet_preimage_request_status_requested_maybe_ticket,
    pallet_subtensor_pallet_event_view_subnet_lease_created_end_block,
};

/// The fixed C fields of the `Unrequested` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Unrequested {
    /// The `ticket` field of this event.
    pub ticket: Tuple,
    /// The `len` field of this event.
    pub len: u32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 20],
}

const _: () = assert!(
    size_of::<Unrequested>() == 64 && align_of::<Unrequested>() == 8,
    "the initialized payload"
);

/// The fixed C fields of the `Requested` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Requested {
    /// The `maybe_ticket` field of this event.
    pub maybe_ticket: pallet_preimage_request_status_requested_maybe_ticket::OptionKindRecord,
    /// The `count` field of this event.
    pub count: u32,
    /// The `maybe_len` field of this event.
    pub maybe_len:
        pallet_subtensor_pallet_event_view_subnet_lease_created_end_block::OptionKindRecord,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 4],
}

const _: () = assert!(
    size_of::<Requested>() == 64 && align_of::<Requested>() == 8,
    "the initialized payload"
);

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `Unrequested` payload.
    pub unrequested: Unrequested,
    /// The `Requested` payload.
    pub requested: Requested,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; 64],
}

const _: () = assert!(
    size_of::<Payload>() == 64 && align_of::<Payload>() == 8,
    "the shared storage of the alternatives"
);

/// The C representation of the tagged value.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct RequestStatusRecord {
    /// The SCALE variant index.
    pub kind: u8,
    /// The initialized bytes before the payload.
    pub padding: [u8; 7],
    /// The selected variant payload.
    pub value: Payload,
}

const _: () = assert!(
    size_of::<RequestStatusRecord>() == 72
        && align_of::<RequestStatusRecord>() == 8
        && core::mem::offset_of!(RequestStatusRecord, value) == 8,
    "the tag and aligned payload"
);

impl From<RequestStatus> for RequestStatusRecord {
    fn from(event: RequestStatus) -> Self {
        let (kind, value) = match event {
            RequestStatus::Unrequested { ticket, len } => (0, Payload { unrequested: Unrequested { ticket, len, padding: [0; 20],  } }),
            RequestStatus::Requested { maybe_ticket, count, maybe_len } => (1, Payload { requested: Requested { maybe_ticket: pallet_preimage_request_status_requested_maybe_ticket::OptionKindRecord::from(maybe_ticket), count, maybe_len: pallet_subtensor_pallet_event_view_subnet_lease_created_end_block::OptionKindRecord::from(maybe_len), padding: [0; 4],  } }),
        };
        Self { kind, padding: [0; 7], value }
    }
}
