//! The type `ethereum.transaction.legacy.TransactionAction`.

use runtime_interface::registry::ethereum::transaction::legacy::transaction_action::TransactionAction;
use runtime_interface::registry::primitive_types::h160;

/// The fixed C fields of the `Call` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Call {
    /// The `value` field of this event.
    pub value: h160::H160,
}

const _: () =
    assert!(size_of::<Call>() == 20 && align_of::<Call>() == 1, "the initialized payload");

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `Call` payload.
    pub call: Call,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; 20],
}

const _: () = assert!(
    size_of::<Payload>() == 20 && align_of::<Payload>() == 1,
    "the shared storage of the alternatives"
);

/// The C representation of the tagged value.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct TransactionActionRecord {
    /// The SCALE variant index.
    pub kind: u8,
    /// The selected variant payload.
    pub value: Payload,
}

const _: () = assert!(
    size_of::<TransactionActionRecord>() == 21
        && align_of::<TransactionActionRecord>() == 1
        && core::mem::offset_of!(TransactionActionRecord, value) == 1,
    "the tag and aligned payload"
);

impl From<TransactionAction> for TransactionActionRecord {
    fn from(event: TransactionAction) -> Self {
        let (kind, value) = match event {
            TransactionAction::Call { value } => (0, Payload { call: Call { value } }),
            TransactionAction::Create => (1, Payload { inactive: [0; 20] }),
        };
        Self { kind, value }
    }
}
