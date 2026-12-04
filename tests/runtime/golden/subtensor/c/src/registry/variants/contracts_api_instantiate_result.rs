//! The type `Result`.

use runtime_interface::registry::variants::contracts_api_instantiate_result::ResultKind;

use crate::registry::pallet_contracts::primitives::instantiate_return::InstantiateReturnRecord;
use crate::registry::sp_runtime::dispatch_error::DispatchErrorRecord;

/// The fixed C fields of the `Ok` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Ok {
    /// The `value` field of this event.
    pub value: InstantiateReturnRecord,
}

const _: () = assert!(
    size_of::<Ok>() == if size_of::<usize>() == 4 { 56 } else { 80 }
        && align_of::<Ok>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

/// The fixed C fields of the `Err` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Err {
    /// The `value` field of this event.
    pub value: DispatchErrorRecord,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 50 } else { 74 }],
}

const _: () = assert!(
    size_of::<Err>() == if size_of::<usize>() == 4 { 56 } else { 80 } && align_of::<Err>() == 1,
    "the initialized payload"
);

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `Ok` payload.
    pub ok: Ok,
    /// The `Err` payload.
    pub error: Err,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; if size_of::<usize>() == 4 { 56 } else { 80 }],
}

const _: () = assert!(
    size_of::<Payload>() == if size_of::<usize>() == 4 { 56 } else { 80 }
        && align_of::<Payload>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the shared storage of the alternatives"
);

/// The C representation of the tagged value.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct ResultKindRecord {
    /// The SCALE variant index.
    pub kind: u8,
    /// The initialized bytes before the payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 3 } else { 7 }],
    /// The selected variant payload.
    pub value: Payload,
}

const _: () = assert!(
    size_of::<ResultKindRecord>() == if size_of::<usize>() == 4 { 60 } else { 88 }
        && align_of::<ResultKindRecord>() == if size_of::<usize>() == 4 { 4 } else { 8 }
        && core::mem::offset_of!(ResultKindRecord, value)
            == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the tag and aligned payload"
);

impl From<ResultKind<'_>> for ResultKindRecord {
    fn from(event: ResultKind<'_>) -> Self {
        let (kind, value) = match event {
            ResultKind::Ok { value } => {
                (0, Payload { ok: Ok { value: InstantiateReturnRecord::from(value) } })
            }
            ResultKind::Err { value } => (
                1,
                Payload {
                    error: Err {
                        value: DispatchErrorRecord::from(value),
                        padding: [0; if size_of::<usize>() == 4 { 50 } else { 74 }],
                    },
                },
            ),
        };
        Self { kind, padding: [0; if size_of::<usize>() == 4 { 3 } else { 7 }], value }
    }
}
