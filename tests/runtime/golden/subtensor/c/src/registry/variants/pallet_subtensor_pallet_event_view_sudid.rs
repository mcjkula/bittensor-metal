//! The type `Result`.

use runtime_interface::registry::variants::pallet_subtensor_pallet_event_view_sudid::ResultKind;

use crate::registry::sp_runtime::dispatch_error::DispatchErrorRecord;

/// The fixed C fields of the `Err` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Err {
    /// The `value` field of this event.
    pub value: DispatchErrorRecord,
}

const _: () = assert!(size_of::<Err>() == 6 && align_of::<Err>() == 1, "the initialized payload");

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `Err` payload.
    pub error: Err,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; 6],
}

const _: () = assert!(
    size_of::<Payload>() == 6 && align_of::<Payload>() == 1,
    "the shared storage of the alternatives"
);

/// The C representation of the tagged value.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct ResultKindRecord {
    /// The SCALE variant index.
    pub kind: u8,
    /// The selected variant payload.
    pub value: Payload,
}

const _: () = assert!(
    size_of::<ResultKindRecord>() == 7
        && align_of::<ResultKindRecord>() == 1
        && core::mem::offset_of!(ResultKindRecord, value) == 1,
    "the tag and aligned payload"
);

impl From<ResultKind> for ResultKindRecord {
    fn from(event: ResultKind) -> Self {
        let (kind, value) = match event {
            ResultKind::Ok => (0, Payload { inactive: [0; 6] }),
            ResultKind::Err { value } => {
                (1, Payload { error: Err { value: DispatchErrorRecord::from(value) } })
            }
        };
        Self { kind, value }
    }
}
