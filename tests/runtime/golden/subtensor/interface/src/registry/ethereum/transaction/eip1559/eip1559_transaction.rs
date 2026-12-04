//! The type `ethereum.transaction.eip1559.EIP1559Transaction`.

use crate::fixed::{self, DecodeError};
use crate::registry::ethereum::transaction::eip2930::transaction_signature::TransactionSignature;
use crate::registry::ethereum::transaction::legacy::transaction_action::{self, TransactionAction};
use crate::registry::primitive_types::u256;
use crate::sequence::{
    ethereum_transaction_eip2930_eip2930_transaction_access_list, system_extrinsic_data,
};

/// The decoded fields of `ethereum.transaction.eip1559.EIP1559Transaction`.
#[derive(Debug, Clone, Copy)]
pub struct Eip1559Transaction<'input> {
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
    pub action: TransactionAction,
    /// The `value` field of this event.
    pub value: u256::U256,
    /// The `input` field of this event.
    pub input: system_extrinsic_data::Cursor<'input>,
    /// The `access_list` field of this event.
    pub access_list: ethereum_transaction_eip2930_eip2930_transaction_access_list::Cursor<'input>,
    /// The `signature` field of this event.
    pub signature: TransactionSignature,
}

impl<'input> Eip1559Transaction<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (chain_id, rest) = fixed::scalar::<u64>(rest)?;
        let (nonce, rest) = u256::U256::decode(rest)?;
        let (max_priority_fee_per_gas, rest) = u256::U256::decode(rest)?;
        let (max_fee_per_gas, rest) = u256::U256::decode(rest)?;
        let (gas_limit, rest) = u256::U256::decode(rest)?;
        let (action, rest) = transaction_action::read(rest)?;
        let (value, rest) = u256::U256::decode(rest)?;
        let (input, rest) = system_extrinsic_data::Cursor::read_event(rest)?;
        let (access_list, rest) =
            ethereum_transaction_eip2930_eip2930_transaction_access_list::Cursor::read_event(rest)?;
        let (signature, rest) = TransactionSignature::decode(rest)?;
        Ok((
            Self {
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
            },
            rest,
        ))
    }
}
