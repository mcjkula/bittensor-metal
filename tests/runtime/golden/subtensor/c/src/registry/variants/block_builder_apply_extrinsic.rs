//! The type `Result`.

use runtime_interface::registry::variants::block_builder_apply_extrinsic::ResultKind;

use crate::registry::sp_runtime::transaction_validity::transaction_validity_error::TransactionValidityErrorRecord;
use crate::registry::variants::pallet_subtensor_pallet_event_view_sudid;

/// The fixed C fields of the `Ok` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Ok {
    /// The `value` field of this event.
    pub value: pallet_subtensor_pallet_event_view_sudid::ResultKindRecord,
}

const _: () = assert!(size_of::<Ok>() == 7 && align_of::<Ok>() == 1, "the initialized payload");

/// The fixed C fields of the `Err` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Err {
    /// The `value` field of this event.
    pub value: TransactionValidityErrorRecord,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 4],
}

const _: () = assert!(size_of::<Err>() == 7 && align_of::<Err>() == 1, "the initialized payload");

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `Ok` payload.
    pub ok: Ok,
    /// The `Err` payload.
    pub error: Err,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; 7],
}

const _: () = assert!(
    size_of::<Payload>() == 7 && align_of::<Payload>() == 1,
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
    size_of::<ResultKindRecord>() == 8
        && align_of::<ResultKindRecord>() == 1
        && core::mem::offset_of!(ResultKindRecord, value) == 1,
    "the tag and aligned payload"
);

impl From<ResultKind> for ResultKindRecord {
    fn from(event: ResultKind) -> Self {
        let (kind, value) = match event {
            ResultKind::Ok { value } => (
                0,
                Payload {
                    ok: Ok {
                        value: pallet_subtensor_pallet_event_view_sudid::ResultKindRecord::from(
                            value,
                        ),
                    },
                },
            ),
            ResultKind::Err { value } => (
                1,
                Payload {
                    error: Err {
                        value: TransactionValidityErrorRecord::from(value),
                        padding: [0; 4],
                    },
                },
            ),
        };
        Self { kind, value }
    }
}
