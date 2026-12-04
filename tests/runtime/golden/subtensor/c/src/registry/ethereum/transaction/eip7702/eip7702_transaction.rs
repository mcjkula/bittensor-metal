//! The type `ethereum.transaction.eip7702.EIP7702Transaction`.

use runtime_interface::registry::ethereum::transaction::eip2930::transaction_signature::TransactionSignature;
use runtime_interface::registry::ethereum::transaction::eip7702::eip7702_transaction::Eip7702Transaction;
use runtime_interface::registry::primitive_types::u256;

use crate::registry::ethereum::transaction::legacy::transaction_action::TransactionActionRecord;
use crate::sequence::Cursor;

/// The fixed C fields of the `Eip7702TransactionRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Eip7702TransactionRecord {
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
    /// The `destination` field of this event.
    pub destination: TransactionActionRecord,
    /// The initialized bytes before `value`.
    pub padding_value: [u8; 3],
    /// The `value` field of this event.
    pub value: u256::U256,
    /// The `data` field of this event.
    pub data: Cursor<16>,
    /// The `access_list` field of this event.
    pub access_list: Cursor<340>,
    /// The `authorization_list` field of this event.
    pub authorization_list: Cursor<345>,
    /// The `signature` field of this event.
    pub signature: TransactionSignature,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 3 } else { 7 }],
}

const _: () = assert!(
    size_of::<Eip7702TransactionRecord>() == if size_of::<usize>() == 4 { 320 } else { 384 }
        && align_of::<Eip7702TransactionRecord>() == 8,
    "the initialized payload"
);

impl From<Eip7702Transaction<'_>> for Eip7702TransactionRecord {
    fn from(decoded: Eip7702Transaction<'_>) -> Self {
        let Eip7702Transaction {
            chain_id,
            nonce,
            max_priority_fee_per_gas,
            max_fee_per_gas,
            gas_limit,
            destination,
            value,
            data,
            access_list,
            authorization_list,
            signature,
        } = decoded;
        Self {
            chain_id,
            nonce,
            max_priority_fee_per_gas,
            max_fee_per_gas,
            gas_limit,
            destination: TransactionActionRecord::from(destination),
            padding_value: [0; 3],
            value,
            data: Cursor::<16>::start_counted(&data.remaining()),
            access_list: Cursor::<340>::start_counted(&access_list.remaining()),
            authorization_list: Cursor::<345>::start_counted(&authorization_list.remaining()),
            signature,
            padding: [0; if size_of::<usize>() == 4 { 3 } else { 7 }],
        }
    }
}
