//! The type `ethereum.transaction.legacy.LegacyTransaction`.

use runtime_interface::registry::ethereum::transaction::legacy::legacy_transaction::LegacyTransaction;
use runtime_interface::registry::ethereum::transaction::legacy::transaction_signature::TransactionSignature;
use runtime_interface::registry::primitive_types::u256;

use crate::registry::ethereum::transaction::legacy::transaction_action::TransactionActionRecord;
use crate::sequence::Cursor;

/// The fixed C fields of the `LegacyTransactionRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct LegacyTransactionRecord {
    /// The `nonce` field of this event.
    pub nonce: u256::U256,
    /// The `gas_price` field of this event.
    pub gas_price: u256::U256,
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
    /// The initialized bytes before `signature`.
    pub padding_signature: [u8; if size_of::<usize>() == 4 { 4 } else { 0 }],
    /// The `signature` field of this event.
    pub signature: TransactionSignature,
}

const _: () = assert!(
    size_of::<LegacyTransactionRecord>() == if size_of::<usize>() == 4 { 248 } else { 264 }
        && align_of::<LegacyTransactionRecord>() == 8,
    "the initialized payload"
);

impl From<LegacyTransaction<'_>> for LegacyTransactionRecord {
    fn from(decoded: LegacyTransaction<'_>) -> Self {
        let LegacyTransaction { nonce, gas_price, gas_limit, action, value, input, signature } =
            decoded;
        Self {
            nonce,
            gas_price,
            gas_limit,
            action: TransactionActionRecord::from(action),
            padding_value: [0; 3],
            value,
            input: Cursor::<16>::start_counted(&input.remaining()),
            padding_signature: [0; if size_of::<usize>() == 4 { 4 } else { 0 }],
            signature,
        }
    }
}
