//! The type `pallet_contracts.storage.ContractInfo`.

use crate::fixed::{self, DecodeError};
use crate::registry::primitive_types::h256;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use crate::sequence::{
    pallet_contracts_storage_contract_delegate_dependencies_fields, system_extrinsic_data,
};

/// The decoded fields of `pallet_contracts.storage.ContractInfo`.
#[derive(Debug, Clone, Copy)]
pub struct Contract<'input> {
    /// The `trie_id` field of this event.
    pub trie_id: system_extrinsic_data::Cursor<'input>,
    /// The `code_hash` field of this event.
    pub code_hash: h256::H256,
    /// The `storage_bytes` field of this event.
    pub storage_bytes: u32,
    /// The `storage_items` field of this event.
    pub storage_items: u32,
    /// The `storage_byte_deposit` field of this event.
    pub storage_byte_deposit: TaoBalance,
    /// The `storage_item_deposit` field of this event.
    pub storage_item_deposit: TaoBalance,
    /// The `storage_base_deposit` field of this event.
    pub storage_base_deposit: TaoBalance,
    /// The `delegate_dependencies` field of this event.
    pub delegate_dependencies:
        pallet_contracts_storage_contract_delegate_dependencies_fields::Cursor<'input>,
}

impl<'input> Contract<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (trie_id, rest) = system_extrinsic_data::Cursor::read_event(rest)?;
        let (code_hash, rest) = h256::H256::decode(rest)?;
        let (storage_bytes, rest) = fixed::scalar::<u32>(rest)?;
        let (storage_items, rest) = fixed::scalar::<u32>(rest)?;
        let (storage_byte_deposit, rest) = TaoBalance::decode(rest)?;
        let (storage_item_deposit, rest) = TaoBalance::decode(rest)?;
        let (storage_base_deposit, rest) = TaoBalance::decode(rest)?;
        let (delegate_dependencies, rest) =
            pallet_contracts_storage_contract_delegate_dependencies_fields::Cursor::read_event(
                rest,
            )?;
        Ok((
            Self {
                trie_id,
                code_hash,
                storage_bytes,
                storage_items,
                storage_byte_deposit,
                storage_item_deposit,
                storage_base_deposit,
                delegate_dependencies,
            },
            rest,
        ))
    }
}
