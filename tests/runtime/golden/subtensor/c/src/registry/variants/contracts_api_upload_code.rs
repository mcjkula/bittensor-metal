//! The type `Result`.

use runtime_interface::registry::pallet_contracts::primitives::code_upload_return::CodeUploadReturn;
use runtime_interface::registry::variants::contracts_api_upload_code::ResultKind;

use crate::registry::sp_runtime::dispatch_error::DispatchErrorRecord;

/// The fixed C fields of the `Ok` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Ok {
    /// The `value` field of this event.
    pub value: CodeUploadReturn,
}

const _: () = assert!(size_of::<Ok>() == 40 && align_of::<Ok>() == 8, "the initialized payload");

/// The fixed C fields of the `Err` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Err {
    /// The `value` field of this event.
    pub value: DispatchErrorRecord,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 34],
}

const _: () = assert!(size_of::<Err>() == 40 && align_of::<Err>() == 1, "the initialized payload");

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `Ok` payload.
    pub ok: Ok,
    /// The `Err` payload.
    pub error: Err,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; 40],
}

const _: () = assert!(
    size_of::<Payload>() == 40 && align_of::<Payload>() == 8,
    "the shared storage of the alternatives"
);

/// The C representation of the tagged value.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct ResultKindRecord {
    /// The SCALE variant index.
    pub kind: u8,
    /// The initialized bytes before the payload.
    pub padding: [u8; 7],
    /// The selected variant payload.
    pub value: Payload,
}

const _: () = assert!(
    size_of::<ResultKindRecord>() == 48
        && align_of::<ResultKindRecord>() == 8
        && core::mem::offset_of!(ResultKindRecord, value) == 8,
    "the tag and aligned payload"
);

impl From<ResultKind> for ResultKindRecord {
    fn from(event: ResultKind) -> Self {
        let (kind, value) = match event {
            ResultKind::Ok { value } => (0, Payload { ok: Ok { value } }),
            ResultKind::Err { value } => (
                1,
                Payload {
                    error: Err { value: DispatchErrorRecord::from(value), padding: [0; 34] },
                },
            ),
        };
        Self { kind, padding: [0; 7], value }
    }
}
