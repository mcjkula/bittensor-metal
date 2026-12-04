//! The type `ethereum.receipt.EIP658ReceiptData`.

use crate::fixed::{self, DecodeError};
use crate::registry::ethbloom::bloom::Bloom;
use crate::registry::primitive_types::u256;
use crate::sequence::fp_rpc_transaction_status_logs::Cursor;

/// The decoded fields of `ethereum.receipt.EIP658ReceiptData`.
#[derive(Debug, Clone, Copy)]
pub struct Eip658Receipt<'input> {
    /// The `status_code` field of this event.
    pub status_code: u8,
    /// The `used_gas` field of this event.
    pub used_gas: u256::U256,
    /// The `logs_bloom` field of this event.
    pub logs_bloom: Bloom,
    /// The `logs` field of this event.
    pub logs: Cursor<'input>,
}

impl<'input> Eip658Receipt<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (status_code, rest) = fixed::scalar::<u8>(rest)?;
        let (used_gas, rest) = u256::U256::decode(rest)?;
        let (logs_bloom, rest) = Bloom::decode(rest)?;
        let (logs, rest) = Cursor::read_event(rest)?;
        Ok((Self { status_code, used_gas, logs_bloom, logs }, rest))
    }
}
