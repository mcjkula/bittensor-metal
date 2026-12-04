//! The type `fp_rpc.TransactionStatus`.

use crate::fixed::{self, DecodeError};
use crate::registry::ethbloom::bloom::Bloom;
use crate::registry::primitive_types::{h160, h256};
use crate::sequence::fp_rpc_transaction_status_logs::Cursor;

/// The decoded fields of `fp_rpc.TransactionStatus`.
#[derive(Debug, Clone, Copy)]
pub struct TransactionStatus<'input> {
    /// The `transaction_hash` field of this event.
    pub transaction_hash: h256::H256,
    /// The `transaction_index` field of this event.
    pub transaction_index: u32,
    /// The `from` field of this event.
    pub from: h160::H160,
    /// The `to` field of this event.
    pub to: Option<h160::H160>,
    /// The `contract_address` field of this event.
    pub contract_address: Option<h160::H160>,
    /// The `logs` field of this event.
    pub logs: Cursor<'input>,
    /// The `logs_bloom` field of this event.
    pub logs_bloom: Bloom,
}

impl<'input> TransactionStatus<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (transaction_hash, rest) = h256::H256::decode(rest)?;
        let (transaction_index, rest) = fixed::scalar::<u32>(rest)?;
        let (from, rest) = h160::H160::decode(rest)?;
        let (to, rest) = h160::read_optional(rest)?;
        let (contract_address, rest) = h160::read_optional(rest)?;
        let (logs, rest) = Cursor::read_event(rest)?;
        let (logs_bloom, rest) = Bloom::decode(rest)?;
        Ok((
            Self {
                transaction_hash,
                transaction_index,
                from,
                to,
                contract_address,
                logs,
                logs_bloom,
            },
            rest,
        ))
    }
}
