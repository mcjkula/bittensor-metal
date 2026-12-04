//! The type `ethereum.header.Header`.

use runtime_interface::registry::ethbloom::bloom::Bloom;
use runtime_interface::registry::ethereum::header::Header;
use runtime_interface::registry::ethereum_types::hash::h64;
use runtime_interface::registry::primitive_types::{h160, h256, u256};

use crate::sequence::Cursor;

/// The fixed C fields of the `HeaderRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct HeaderRecord {
    /// The `parent_hash` field of this event.
    pub parent_hash: h256::H256,
    /// The `ommers_hash` field of this event.
    pub ommers_hash: h256::H256,
    /// The `beneficiary` field of this event.
    pub beneficiary: h160::H160,
    /// The `state_root` field of this event.
    pub state_root: h256::H256,
    /// The `transactions_root` field of this event.
    pub transactions_root: h256::H256,
    /// The `receipts_root` field of this event.
    pub receipts_root: h256::H256,
    /// The `logs_bloom` field of this event.
    pub logs_bloom: Bloom,
    /// The initialized bytes before `difficulty`.
    pub padding_difficulty: [u8; 4],
    /// The `difficulty` field of this event.
    pub difficulty: u256::U256,
    /// The `number` field of this event.
    pub number: u256::U256,
    /// The `gas_limit` field of this event.
    pub gas_limit: u256::U256,
    /// The `gas_used` field of this event.
    pub gas_used: u256::U256,
    /// The `timestamp` field of this event.
    pub timestamp: u64,
    /// The `extra_data` field of this event.
    pub extra_data: Cursor<16>,
    /// The `mix_hash` field of this event.
    pub mix_hash: h256::H256,
    /// The `nonce` field of this event.
    pub nonce: h64::H64,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 4 } else { 0 }],
}

const _: () = assert!(
    size_of::<HeaderRecord>() == if size_of::<usize>() == 4 { 640 } else { 656 }
        && align_of::<HeaderRecord>() == 8,
    "the initialized payload"
);

impl From<Header<'_>> for HeaderRecord {
    fn from(decoded: Header<'_>) -> Self {
        let Header {
            parent_hash,
            ommers_hash,
            beneficiary,
            state_root,
            transactions_root,
            receipts_root,
            logs_bloom,
            difficulty,
            number,
            gas_limit,
            gas_used,
            timestamp,
            extra_data,
            mix_hash,
            nonce,
        } = decoded;
        Self {
            parent_hash,
            ommers_hash,
            beneficiary,
            state_root,
            transactions_root,
            receipts_root,
            logs_bloom,
            padding_difficulty: [0; 4],
            difficulty,
            number,
            gas_limit,
            gas_used,
            timestamp,
            extra_data: Cursor::<16>::start_counted(&extra_data.remaining()),
            mix_hash,
            nonce,
            padding: [0; if size_of::<usize>() == 4 { 4 } else { 0 }],
        }
    }
}
