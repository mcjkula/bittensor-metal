//! The type `pallet_contracts.storage.ContractInfo`.

use runtime_interface::registry::pallet_contracts::storage::contract::Contract;
use runtime_interface::registry::primitive_types::h256;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

use crate::sequence::Cursor;

/// The fixed C fields of the `ContractRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct ContractRecord {
    /// The `trie_id` field of this event.
    pub trie_id: Cursor<16>,
    /// The `code_hash` field of this event.
    pub code_hash: h256::H256,
    /// The `storage_bytes` field of this event.
    pub storage_bytes: u32,
    /// The `storage_items` field of this event.
    pub storage_items: u32,
    /// The initialized bytes before `storage_byte_deposit`.
    pub padding_storage_byte_deposit: [u8; if size_of::<usize>() == 4 { 4 } else { 0 }],
    /// The `storage_byte_deposit` field of this event.
    pub storage_byte_deposit: TaoBalance,
    /// The `storage_item_deposit` field of this event.
    pub storage_item_deposit: TaoBalance,
    /// The `storage_base_deposit` field of this event.
    pub storage_base_deposit: TaoBalance,
    /// The `delegate_dependencies` field of this event.
    pub delegate_dependencies: Cursor<598>,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 4 } else { 0 }],
}

const _: () = assert!(
    size_of::<ContractRecord>() == if size_of::<usize>() == 4 { 112 } else { 144 }
        && align_of::<ContractRecord>() == 8,
    "the initialized payload"
);

impl From<Contract<'_>> for ContractRecord {
    fn from(decoded: Contract<'_>) -> Self {
        let Contract {
            trie_id,
            code_hash,
            storage_bytes,
            storage_items,
            storage_byte_deposit,
            storage_item_deposit,
            storage_base_deposit,
            delegate_dependencies,
        } = decoded;
        Self {
            trie_id: Cursor::<16>::start_counted(&trie_id.remaining()),
            code_hash,
            storage_bytes,
            storage_items,
            padding_storage_byte_deposit: [0; if size_of::<usize>() == 4 { 4 } else { 0 }],
            storage_byte_deposit,
            storage_item_deposit,
            storage_base_deposit,
            delegate_dependencies: Cursor::<598>::start_counted(&delegate_dependencies.remaining()),
            padding: [0; if size_of::<usize>() == 4 { 4 } else { 0 }],
        }
    }
}
