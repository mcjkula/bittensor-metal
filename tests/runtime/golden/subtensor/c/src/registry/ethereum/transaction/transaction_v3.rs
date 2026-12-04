//! The type `ethereum.transaction.TransactionV3`.

use runtime_interface::registry::ethereum::transaction::transaction_v3::TransactionV3;

use crate::registry::ethereum::transaction::eip1559::eip1559_transaction::Eip1559TransactionRecord;
use crate::registry::ethereum::transaction::eip2930::eip2930_transaction::Eip2930TransactionRecord;
use crate::registry::ethereum::transaction::eip7702::eip7702_transaction::Eip7702TransactionRecord;
use crate::registry::ethereum::transaction::legacy::legacy_transaction::LegacyTransactionRecord;

/// The fixed C fields of the `Legacy` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Legacy {
    /// The `value` field of this event.
    pub value: LegacyTransactionRecord,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 72 } else { 120 }],
}

const _: () = assert!(
    size_of::<Legacy>() == if size_of::<usize>() == 4 { 320 } else { 384 }
        && align_of::<Legacy>() == 8,
    "the initialized payload"
);

/// The fixed C fields of the `EIP2930` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Eip2930 {
    /// The `value` field of this event.
    pub value: Eip2930TransactionRecord,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 48 } else { 72 }],
}

const _: () = assert!(
    size_of::<Eip2930>() == if size_of::<usize>() == 4 { 320 } else { 384 }
        && align_of::<Eip2930>() == 8,
    "the initialized payload"
);

/// The fixed C fields of the `EIP1559` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Eip1559 {
    /// The `value` field of this event.
    pub value: Eip1559TransactionRecord,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 16 } else { 40 }],
}

const _: () = assert!(
    size_of::<Eip1559>() == if size_of::<usize>() == 4 { 320 } else { 384 }
        && align_of::<Eip1559>() == 8,
    "the initialized payload"
);

/// The fixed C fields of the `EIP7702` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Eip7702 {
    /// The `value` field of this event.
    pub value: Eip7702TransactionRecord,
}

const _: () = assert!(
    size_of::<Eip7702>() == if size_of::<usize>() == 4 { 320 } else { 384 }
        && align_of::<Eip7702>() == 8,
    "the initialized payload"
);

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `Legacy` payload.
    pub legacy: Legacy,
    /// The `EIP2930` payload.
    pub eip2930: Eip2930,
    /// The `EIP1559` payload.
    pub eip1559: Eip1559,
    /// The `EIP7702` payload.
    pub eip7702: Eip7702,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; if size_of::<usize>() == 4 { 320 } else { 384 }],
}

const _: () = assert!(
    size_of::<Payload>() == if size_of::<usize>() == 4 { 320 } else { 384 }
        && align_of::<Payload>() == 8,
    "the shared storage of the alternatives"
);

/// The C representation of the tagged value.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct TransactionV3Record {
    /// The SCALE variant index.
    pub kind: u8,
    /// The initialized bytes before the payload.
    pub padding: [u8; 7],
    /// The selected variant payload.
    pub value: Payload,
}

const _: () = assert!(
    size_of::<TransactionV3Record>() == if size_of::<usize>() == 4 { 328 } else { 392 }
        && align_of::<TransactionV3Record>() == 8
        && core::mem::offset_of!(TransactionV3Record, value) == 8,
    "the tag and aligned payload"
);

impl From<TransactionV3<'_>> for TransactionV3Record {
    fn from(event: TransactionV3<'_>) -> Self {
        let (kind, value) = match event {
            TransactionV3::Legacy { value } => (
                0,
                Payload {
                    legacy: Legacy {
                        value: LegacyTransactionRecord::from(value),
                        padding: [0; if size_of::<usize>() == 4 { 72 } else { 120 }],
                    },
                },
            ),
            TransactionV3::Eip2930 { value } => (
                1,
                Payload {
                    eip2930: Eip2930 {
                        value: Eip2930TransactionRecord::from(value),
                        padding: [0; if size_of::<usize>() == 4 { 48 } else { 72 }],
                    },
                },
            ),
            TransactionV3::Eip1559 { value } => (
                2,
                Payload {
                    eip1559: Eip1559 {
                        value: Eip1559TransactionRecord::from(value),
                        padding: [0; if size_of::<usize>() == 4 { 16 } else { 40 }],
                    },
                },
            ),
            TransactionV3::Eip7702 { value } => {
                (3, Payload { eip7702: Eip7702 { value: Eip7702TransactionRecord::from(value) } })
            }
        };
        Self { kind, padding: [0; 7], value }
    }
}
