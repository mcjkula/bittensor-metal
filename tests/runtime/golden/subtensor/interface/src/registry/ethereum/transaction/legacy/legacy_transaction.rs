//! The type `ethereum.transaction.legacy.LegacyTransaction`.

use crate::fixed::DecodeError;
use crate::registry::ethereum::transaction::legacy::transaction_action::{self, TransactionAction};
use crate::registry::ethereum::transaction::legacy::transaction_signature::TransactionSignature;
use crate::registry::primitive_types::u256;
use crate::sequence::system_extrinsic_data::Cursor;

/// The decoded fields of `ethereum.transaction.legacy.LegacyTransaction`.
#[derive(Debug, Clone, Copy)]
pub struct LegacyTransaction<'input> {
    /// The `nonce` field of this event.
    pub nonce: u256::U256,
    /// The `gas_price` field of this event.
    pub gas_price: u256::U256,
    /// The `gas_limit` field of this event.
    pub gas_limit: u256::U256,
    /// The `action` field of this event.
    pub action: TransactionAction,
    /// The `value` field of this event.
    pub value: u256::U256,
    /// The `input` field of this event.
    pub input: Cursor<'input>,
    /// The `signature` field of this event.
    pub signature: TransactionSignature,
}

impl<'input> LegacyTransaction<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (nonce, rest) = u256::U256::decode(rest)?;
        let (gas_price, rest) = u256::U256::decode(rest)?;
        let (gas_limit, rest) = u256::U256::decode(rest)?;
        let (action, rest) = transaction_action::read(rest)?;
        let (value, rest) = u256::U256::decode(rest)?;
        let (input, rest) = Cursor::read_event(rest)?;
        let (signature, rest) = TransactionSignature::decode(rest)?;
        Ok((Self { nonce, gas_price, gas_limit, action, value, input, signature }, rest))
    }
}
