//! The type `sp_runtime.transaction_validity.UnknownTransaction`.

use runtime_interface::registry::sp_runtime::transaction_validity::unknown_transaction::UnknownTransaction;

/// The fixed C fields of the `Custom` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Code {
    /// The `value` field of this event.
    pub value: u8,
}

const _: () = assert!(size_of::<Code>() == 1 && align_of::<Code>() == 1, "the initialized payload");

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `Custom` payload.
    pub custom: Code,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; 1],
}

const _: () = assert!(
    size_of::<Payload>() == 1 && align_of::<Payload>() == 1,
    "the shared storage of the alternatives"
);

/// The C representation of the tagged value.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct UnknownTransactionRecord {
    /// The SCALE variant index.
    pub kind: u8,
    /// The selected variant payload.
    pub value: Payload,
}

const _: () = assert!(
    size_of::<UnknownTransactionRecord>() == 2
        && align_of::<UnknownTransactionRecord>() == 1
        && core::mem::offset_of!(UnknownTransactionRecord, value) == 1,
    "the tag and aligned payload"
);

impl From<UnknownTransaction> for UnknownTransactionRecord {
    fn from(event: UnknownTransaction) -> Self {
        let (kind, value) = match event {
            UnknownTransaction::CannotLookup => (0, Payload { inactive: [0; 1] }),
            UnknownTransaction::NoUnsignedValidator => (1, Payload { inactive: [0; 1] }),
            UnknownTransaction::Code { value } => (2, Payload { custom: Code { value } }),
        };
        Self { kind, value }
    }
}
