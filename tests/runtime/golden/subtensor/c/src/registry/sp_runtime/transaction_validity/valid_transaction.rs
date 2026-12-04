//! The type `sp_runtime.transaction_validity.ValidTransaction`.

use runtime_interface::registry::sp_runtime::transaction_validity::valid_transaction::ValidTransaction;

use crate::sequence::Cursor;

/// The fixed C fields of the `ValidTransactionRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct ValidTransactionRecord {
    /// The `priority` field of this event.
    pub priority: u64,
    /// The `requires` field of this event.
    pub requires: Cursor<125>,
    /// The `provides` field of this event.
    pub provides: Cursor<125>,
    /// The `longevity` field of this event.
    pub longevity: u64,
    /// The `propagate` field of this event.
    pub propagate: u8,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 7],
}

const _: () = assert!(
    size_of::<ValidTransactionRecord>() == if size_of::<usize>() == 4 { 64 } else { 104 }
        && align_of::<ValidTransactionRecord>() == 8,
    "the initialized payload"
);

impl From<ValidTransaction<'_>> for ValidTransactionRecord {
    fn from(decoded: ValidTransaction<'_>) -> Self {
        let ValidTransaction { priority, requires, provides, longevity, propagate } = decoded;
        Self {
            priority,
            requires: Cursor::<125>::start_counted(&requires.remaining()),
            provides: Cursor::<125>::start_counted(&provides.remaining()),
            longevity,
            propagate,
            padding: [0; 7],
        }
    }
}
