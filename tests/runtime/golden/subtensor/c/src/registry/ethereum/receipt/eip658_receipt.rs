//! The type `ethereum.receipt.EIP658ReceiptData`.

use runtime_interface::registry::ethbloom::bloom::Bloom;
use runtime_interface::registry::ethereum::receipt::eip658_receipt::Eip658Receipt;
use runtime_interface::registry::primitive_types::u256;

use crate::sequence::Cursor;

/// The fixed C fields of the `Eip658ReceiptRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Eip658ReceiptRecord {
    /// The `status_code` field of this event.
    pub status_code: u8,
    /// The initialized bytes before `used_gas`.
    pub padding_used_gas: [u8; 7],
    /// The `used_gas` field of this event.
    pub used_gas: u256::U256,
    /// The `logs_bloom` field of this event.
    pub logs_bloom: Bloom,
    /// The `logs` field of this event.
    pub logs: Cursor<570>,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 4 } else { 0 }],
}

const _: () = assert!(
    size_of::<Eip658ReceiptRecord>() == if size_of::<usize>() == 4 { 320 } else { 336 }
        && align_of::<Eip658ReceiptRecord>() == 8,
    "the initialized payload"
);

impl From<Eip658Receipt<'_>> for Eip658ReceiptRecord {
    fn from(decoded: Eip658Receipt<'_>) -> Self {
        let Eip658Receipt { status_code, used_gas, logs_bloom, logs } = decoded;
        Self {
            status_code,
            padding_used_gas: [0; 7],
            used_gas,
            logs_bloom,
            logs: Cursor::<570>::start_counted(&logs.remaining()),
            padding: [0; if size_of::<usize>() == 4 { 4 } else { 0 }],
        }
    }
}
