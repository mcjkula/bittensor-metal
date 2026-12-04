//! The type `ethereum.receipt.ReceiptV4`.

use runtime_interface::registry::ethereum::receipt::receipt_v4::ReceiptV4;

use crate::registry::ethereum::receipt::eip658_receipt::Eip658ReceiptRecord;

/// The fixed C fields of the `Legacy` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Legacy {
    /// The `value` field of this event.
    pub value: Eip658ReceiptRecord,
}

const _: () = assert!(
    size_of::<Legacy>() == if size_of::<usize>() == 4 { 320 } else { 336 }
        && align_of::<Legacy>() == 8,
    "the initialized payload"
);

/// The fixed C fields of the `EIP2930` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Eip2930 {
    /// The `value` field of this event.
    pub value: Eip658ReceiptRecord,
}

const _: () = assert!(
    size_of::<Eip2930>() == if size_of::<usize>() == 4 { 320 } else { 336 }
        && align_of::<Eip2930>() == 8,
    "the initialized payload"
);

/// The fixed C fields of the `EIP1559` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Eip1559 {
    /// The `value` field of this event.
    pub value: Eip658ReceiptRecord,
}

const _: () = assert!(
    size_of::<Eip1559>() == if size_of::<usize>() == 4 { 320 } else { 336 }
        && align_of::<Eip1559>() == 8,
    "the initialized payload"
);

/// The fixed C fields of the `EIP7702` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Eip7702 {
    /// The `value` field of this event.
    pub value: Eip658ReceiptRecord,
}

const _: () = assert!(
    size_of::<Eip7702>() == if size_of::<usize>() == 4 { 320 } else { 336 }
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
    pub inactive: [u8; if size_of::<usize>() == 4 { 320 } else { 336 }],
}

const _: () = assert!(
    size_of::<Payload>() == if size_of::<usize>() == 4 { 320 } else { 336 }
        && align_of::<Payload>() == 8,
    "the shared storage of the alternatives"
);

/// The C representation of the tagged value.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct ReceiptV4Record {
    /// The SCALE variant index.
    pub kind: u8,
    /// The initialized bytes before the payload.
    pub padding: [u8; 7],
    /// The selected variant payload.
    pub value: Payload,
}

const _: () = assert!(
    size_of::<ReceiptV4Record>() == if size_of::<usize>() == 4 { 328 } else { 344 }
        && align_of::<ReceiptV4Record>() == 8
        && core::mem::offset_of!(ReceiptV4Record, value) == 8,
    "the tag and aligned payload"
);

impl From<ReceiptV4<'_>> for ReceiptV4Record {
    fn from(event: ReceiptV4<'_>) -> Self {
        let (kind, value) = match event {
            ReceiptV4::Legacy { value } => {
                (0, Payload { legacy: Legacy { value: Eip658ReceiptRecord::from(value) } })
            }
            ReceiptV4::Eip2930 { value } => {
                (1, Payload { eip2930: Eip2930 { value: Eip658ReceiptRecord::from(value) } })
            }
            ReceiptV4::Eip1559 { value } => {
                (2, Payload { eip1559: Eip1559 { value: Eip658ReceiptRecord::from(value) } })
            }
            ReceiptV4::Eip7702 { value } => {
                (3, Payload { eip7702: Eip7702 { value: Eip658ReceiptRecord::from(value) } })
            }
        };
        Self { kind, padding: [0; 7], value }
    }
}
