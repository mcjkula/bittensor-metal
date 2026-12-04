//! The type `sp_runtime.transaction_validity.InvalidTransaction`.

use runtime_interface::registry::sp_runtime::transaction_validity::invalid_transaction::InvalidTransaction;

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
pub struct InvalidTransactionRecord {
    /// The SCALE variant index.
    pub kind: u8,
    /// The selected variant payload.
    pub value: Payload,
}

const _: () = assert!(
    size_of::<InvalidTransactionRecord>() == 2
        && align_of::<InvalidTransactionRecord>() == 1
        && core::mem::offset_of!(InvalidTransactionRecord, value) == 1,
    "the tag and aligned payload"
);

impl From<InvalidTransaction> for InvalidTransactionRecord {
    fn from(event: InvalidTransaction) -> Self {
        let (kind, value) = match event {
            InvalidTransaction::Call => (0, Payload { inactive: [0; 1] }),
            InvalidTransaction::Payment => (1, Payload { inactive: [0; 1] }),
            InvalidTransaction::Future => (2, Payload { inactive: [0; 1] }),
            InvalidTransaction::Stale => (3, Payload { inactive: [0; 1] }),
            InvalidTransaction::BadProof => (4, Payload { inactive: [0; 1] }),
            InvalidTransaction::AncientBirthBlock => (5, Payload { inactive: [0; 1] }),
            InvalidTransaction::ExhaustsResources => (6, Payload { inactive: [0; 1] }),
            InvalidTransaction::Code { value } => (7, Payload { custom: Code { value } }),
            InvalidTransaction::BadMandatory => (8, Payload { inactive: [0; 1] }),
            InvalidTransaction::MandatoryValidation => (9, Payload { inactive: [0; 1] }),
            InvalidTransaction::BadSigner => (10, Payload { inactive: [0; 1] }),
            InvalidTransaction::IndeterminateImplicit => (11, Payload { inactive: [0; 1] }),
            InvalidTransaction::UnknownOrigin => (12, Payload { inactive: [0; 1] }),
        };
        Self { kind, value }
    }
}
