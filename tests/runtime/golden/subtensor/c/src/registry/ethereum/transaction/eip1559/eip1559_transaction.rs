//! The type `ethereum.transaction.eip1559.EIP1559Transaction`.

use runtime_interface::registry::ethereum::transaction::eip1559::eip1559_transaction::Eip1559Transaction;
use runtime_interface::registry::ethereum::transaction::eip2930::transaction_signature::TransactionSignature;
use runtime_interface::registry::primitive_types::u256;

use crate::registry::ethereum::transaction::legacy::transaction_action::TransactionActionRecord;
use crate::sequence::Cursor;

/// The fixed C fields of the `Eip1559TransactionRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Eip1559TransactionRecord {
    /// The `chain_id` field of this event.
    pub chain_id: u64,
    /// The `nonce` field of this event.
    pub nonce: u256::U256,
    /// The `max_priority_fee_per_gas` field of this event.
    pub max_priority_fee_per_gas: u256::U256,
    /// The `max_fee_per_gas` field of this event.
    pub max_fee_per_gas: u256::U256,
    /// The `gas_limit` field of this event.
    pub gas_limit: u256::U256,
    /// The `action` field of this event.
    pub action: TransactionActionRecord,
    /// The initialized bytes before `value`.
    pub padding_value: [u8; 3],
    /// The `value` field of this event.
    pub value: u256::U256,
    /// The `input` field of this event.
    pub input: Cursor<16>,
    /// The `access_list` field of this event.
    pub access_list: Cursor<340>,
    /// The `signature` field of this event.
    pub signature: TransactionSignature,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 7],
}

const _: () = assert!(
    size_of::<Eip1559TransactionRecord>() == if size_of::<usize>() == 4 { 304 } else { 344 }
        && align_of::<Eip1559TransactionRecord>() == 8,
    "the initialized payload"
);

impl From<Eip1559Transaction<'_>> for Eip1559TransactionRecord {
    fn from(decoded: Eip1559Transaction<'_>) -> Self {
        let Eip1559Transaction {
            chain_id,
            nonce,
            max_priority_fee_per_gas,
            max_fee_per_gas,
            gas_limit,
            action,
            value,
            input,
            access_list,
            signature,
        } = decoded;
        Self {
            chain_id,
            nonce,
            max_priority_fee_per_gas,
            max_fee_per_gas,
            gas_limit,
            action: TransactionActionRecord::from(action),
            padding_value: [0; 3],
            value,
            input: Cursor::<16>::start_counted(&input.remaining()),
            access_list: Cursor::<340>::start_counted(&access_list.remaining()),
            signature,
            padding: [0; 7],
        }
    }
}
