//! The type `Result`.

use runtime_interface::registry::variants::tagged_transaction_queue_validate_transaction::ResultKind;

use crate::registry::sp_runtime::transaction_validity::transaction_validity_error::TransactionValidityErrorRecord;
use crate::registry::sp_runtime::transaction_validity::valid_transaction::ValidTransactionRecord;

/// The fixed C fields of the `Ok` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Ok {
    /// The `value` field of this event.
    pub value: ValidTransactionRecord,
}

const _: () = assert!(
    size_of::<Ok>() == if size_of::<usize>() == 4 { 64 } else { 104 } && align_of::<Ok>() == 8,
    "the initialized payload"
);

/// The fixed C fields of the `Err` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Err {
    /// The `value` field of this event.
    pub value: TransactionValidityErrorRecord,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 61 } else { 101 }],
}

const _: () = assert!(
    size_of::<Err>() == if size_of::<usize>() == 4 { 64 } else { 104 } && align_of::<Err>() == 1,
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
    pub inactive: [u8; if size_of::<usize>() == 4 { 64 } else { 104 }],
}

const _: () = assert!(
    size_of::<Payload>() == if size_of::<usize>() == 4 { 64 } else { 104 }
        && align_of::<Payload>() == 8,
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
    size_of::<ResultKindRecord>() == if size_of::<usize>() == 4 { 72 } else { 112 }
        && align_of::<ResultKindRecord>() == 8
        && core::mem::offset_of!(ResultKindRecord, value) == 8,
    "the tag and aligned payload"
);

impl From<ResultKind<'_>> for ResultKindRecord {
    fn from(event: ResultKind<'_>) -> Self {
        let (kind, value) = match event {
            ResultKind::Ok { value } => {
                (0, Payload { ok: Ok { value: ValidTransactionRecord::from(value) } })
            }
            ResultKind::Err { value } => (
                1,
                Payload {
                    error: Err {
                        value: TransactionValidityErrorRecord::from(value),
                        padding: [0; if size_of::<usize>() == 4 { 61 } else { 101 }],
                    },
                },
            ),
        };
        Self { kind, padding: [0; 7], value }
    }
}
