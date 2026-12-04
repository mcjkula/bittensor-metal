//! The type `ethereum.transaction.eip7702.EIP7702Transaction`.

use crate::fixed::{self, DecodeError};
use crate::registry::ethereum::transaction::eip2930::transaction_signature::TransactionSignature;
use crate::registry::ethereum::transaction::legacy::transaction_action::{self, TransactionAction};
use crate::registry::primitive_types::u256;
use crate::sequence::{
    ethereum_transaction_eip2930_eip2930_transaction_access_list,
    ethereum_transaction_eip7702_eip7702_transaction_authorization_list, system_extrinsic_data,
};

/// The decoded fields of `ethereum.transaction.eip7702.EIP7702Transaction`.
#[derive(Debug, Clone, Copy)]
pub struct Eip7702Transaction<'input> {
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
    pub destination: TransactionAction,
    /// The `value` field of this event.
    pub value: u256::U256,
    /// The `data` field of this event.
    pub data: system_extrinsic_data::Cursor<'input>,
    /// The `access_list` field of this event.
    pub access_list: ethereum_transaction_eip2930_eip2930_transaction_access_list::Cursor<'input>,
    /// The `authorization_list` field of this event.
    pub authorization_list:
        ethereum_transaction_eip7702_eip7702_transaction_authorization_list::Cursor<'input>,
    /// The `signature` field of this event.
    pub signature: TransactionSignature,
}

impl<'input> Eip7702Transaction<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (chain_id, rest) = fixed::scalar::<u64>(rest)?;
        let (nonce, rest) = u256::U256::decode(rest)?;
        let (max_priority_fee_per_gas, rest) = u256::U256::decode(rest)?;
        let (max_fee_per_gas, rest) = u256::U256::decode(rest)?;
        let (gas_limit, rest) = u256::U256::decode(rest)?;
        let (destination, rest) = transaction_action::read(rest)?;
        let (value, rest) = u256::U256::decode(rest)?;
        let (data, rest) = system_extrinsic_data::Cursor::read_event(rest)?;
        let (access_list, rest) =
            ethereum_transaction_eip2930_eip2930_transaction_access_list::Cursor::read_event(rest)?;
        let (authorization_list, rest) = ethereum_transaction_eip7702_eip7702_transaction_authorization_list::Cursor::read_event(rest)?;
        let (signature, rest) = TransactionSignature::decode(rest)?;
        Ok((
            Self {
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
            },
            rest,
        ))
    }
}
