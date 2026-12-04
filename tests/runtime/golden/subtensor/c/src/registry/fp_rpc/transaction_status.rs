//! The type `fp_rpc.TransactionStatus`.

use runtime_interface::registry::ethbloom::bloom::Bloom;
use runtime_interface::registry::fp_rpc::transaction_status::TransactionStatus;
use runtime_interface::registry::primitive_types::{h160, h256};

use crate::registry::primitive_types::h160::OptionalH160;
use crate::sequence::Cursor;

/// The fixed C fields of the `TransactionStatusRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct TransactionStatusRecord {
    /// The `transaction_hash` field of this event.
    pub transaction_hash: h256::H256,
    /// The `transaction_index` field of this event.
    pub transaction_index: u32,
    /// The `from` field of this event.
    pub from: h160::H160,
    /// The `to` field of this event.
    pub to: OptionalH160,
    /// The `contract_address` field of this event.
    pub contract_address: OptionalH160,
    /// The initialized bytes before `logs`.
    pub padding_logs: [u8; if size_of::<usize>() == 4 { 2 } else { 6 }],
    /// The `logs` field of this event.
    pub logs: Cursor<570>,
    /// The `logs_bloom` field of this event.
    pub logs_bloom: Bloom,
}

const _: () = assert!(
    size_of::<TransactionStatusRecord>() == if size_of::<usize>() == 4 { 376 } else { 400 }
        && align_of::<TransactionStatusRecord>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

impl From<TransactionStatus<'_>> for TransactionStatusRecord {
    fn from(decoded: TransactionStatus<'_>) -> Self {
        let TransactionStatus {
            transaction_hash,
            transaction_index,
            from,
            to,
            contract_address,
            logs,
            logs_bloom,
        } = decoded;
        Self {
            transaction_hash,
            transaction_index,
            from,
            to: OptionalH160::from(to),
            contract_address: OptionalH160::from(contract_address),
            padding_logs: [0; if size_of::<usize>() == 4 { 2 } else { 6 }],
            logs: Cursor::<570>::start_counted(&logs.remaining()),
            logs_bloom,
        }
    }
}
