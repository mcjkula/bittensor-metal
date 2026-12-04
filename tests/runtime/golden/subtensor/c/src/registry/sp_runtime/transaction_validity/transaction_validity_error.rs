//! The type `sp_runtime.transaction_validity.TransactionValidityError`.

use runtime_interface::registry::sp_runtime::transaction_validity::transaction_validity_error::TransactionValidityError;

use crate::registry::sp_runtime::transaction_validity::invalid_transaction::InvalidTransactionRecord;
use crate::registry::sp_runtime::transaction_validity::unknown_transaction::UnknownTransactionRecord;

/// The fixed C fields of the `Invalid` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Invalid {
    /// The `value` field of this event.
    pub value: InvalidTransactionRecord,
}

const _: () =
    assert!(size_of::<Invalid>() == 2 && align_of::<Invalid>() == 1, "the initialized payload");

/// The fixed C fields of the `Unknown` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct UnknownTransaction {
    /// The `value` field of this event.
    pub value: UnknownTransactionRecord,
}

const _: () = assert!(
    size_of::<UnknownTransaction>() == 2 && align_of::<UnknownTransaction>() == 1,
    "the initialized payload"
);

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `Invalid` payload.
    pub invalid: Invalid,
    /// The `Unknown` payload.
    pub unknown: UnknownTransaction,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; 2],
}

const _: () = assert!(
    size_of::<Payload>() == 2 && align_of::<Payload>() == 1,
    "the shared storage of the alternatives"
);

/// The C representation of the tagged value.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct TransactionValidityErrorRecord {
    /// The SCALE variant index.
    pub kind: u8,
    /// The selected variant payload.
    pub value: Payload,
}

const _: () = assert!(
    size_of::<TransactionValidityErrorRecord>() == 3
        && align_of::<TransactionValidityErrorRecord>() == 1
        && core::mem::offset_of!(TransactionValidityErrorRecord, value) == 1,
    "the tag and aligned payload"
);

impl From<TransactionValidityError> for TransactionValidityErrorRecord {
    fn from(event: TransactionValidityError) -> Self {
        let (kind, value) = match event {
            TransactionValidityError::Invalid { value } => {
                (0, Payload { invalid: Invalid { value: InvalidTransactionRecord::from(value) } })
            }
            TransactionValidityError::UnknownTransaction { value } => (
                1,
                Payload {
                    unknown: UnknownTransaction { value: UnknownTransactionRecord::from(value) },
                },
            ),
        };
        Self { kind, value }
    }
}
