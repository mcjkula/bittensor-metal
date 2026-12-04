//! The type `pallet_preimage.OldRequestStatus`.

use runtime_interface::registry::pallet_preimage::old_request_status::OldRequestStatus;
use runtime_interface::registry::tuples::account_id32_tao_balance::Tuple;

use crate::registry::variants::{
    pallet_preimage_old_request_status_requested_deposit,
    pallet_subtensor_pallet_event_view_subnet_lease_created_end_block,
};

/// The fixed C fields of the `Unrequested` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Unrequested {
    /// The `deposit` field of this event.
    pub deposit: Tuple,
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
    /// The `deposit` field of this event.
    pub deposit: pallet_preimage_old_request_status_requested_deposit::OptionKindRecord,
    /// The `count` field of this event.
    pub count: u32,
    /// The `len` field of this event.
    pub len: pallet_subtensor_pallet_event_view_subnet_lease_created_end_block::OptionKindRecord,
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
pub struct OldRequestStatusRecord {
    /// The SCALE variant index.
    pub kind: u8,
    /// The initialized bytes before the payload.
    pub padding: [u8; 7],
    /// The selected variant payload.
    pub value: Payload,
}

const _: () = assert!(
    size_of::<OldRequestStatusRecord>() == 72
        && align_of::<OldRequestStatusRecord>() == 8
        && core::mem::offset_of!(OldRequestStatusRecord, value) == 8,
    "the tag and aligned payload"
);

impl From<OldRequestStatus> for OldRequestStatusRecord {
    fn from(event: OldRequestStatus) -> Self {
        let (kind, value) = match event {
            OldRequestStatus::Unrequested { deposit, len } => (0, Payload { unrequested: Unrequested { deposit, len, padding: [0; 20],  } }),
            OldRequestStatus::Requested { deposit, count, len } => (1, Payload { requested: Requested { deposit: pallet_preimage_old_request_status_requested_deposit::OptionKindRecord::from(deposit), count, len: pallet_subtensor_pallet_event_view_subnet_lease_created_end_block::OptionKindRecord::from(len), padding: [0; 4],  } }),
        };
        Self { kind, padding: [0; 7], value }
    }
}
