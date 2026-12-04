//! The type `ethereum.header.Header`.

use crate::fixed::{self, DecodeError};
use crate::registry::ethbloom::bloom::Bloom;
use crate::registry::ethereum_types::hash::h64;
use crate::registry::primitive_types::{h160, h256, u256};
use crate::sequence::system_extrinsic_data::Cursor;

/// The decoded fields of `ethereum.header.Header`.
#[derive(Debug, Clone, Copy)]
pub struct Header<'input> {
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
    pub extra_data: Cursor<'input>,
    /// The `mix_hash` field of this event.
    pub mix_hash: h256::H256,
    /// The `nonce` field of this event.
    pub nonce: h64::H64,
}

impl<'input> Header<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (parent_hash, rest) = h256::H256::decode(rest)?;
        let (ommers_hash, rest) = h256::H256::decode(rest)?;
        let (beneficiary, rest) = h160::H160::decode(rest)?;
        let (state_root, rest) = h256::H256::decode(rest)?;
        let (transactions_root, rest) = h256::H256::decode(rest)?;
        let (receipts_root, rest) = h256::H256::decode(rest)?;
        let (logs_bloom, rest) = Bloom::decode(rest)?;
        let (difficulty, rest) = u256::U256::decode(rest)?;
        let (number, rest) = u256::U256::decode(rest)?;
        let (gas_limit, rest) = u256::U256::decode(rest)?;
        let (gas_used, rest) = u256::U256::decode(rest)?;
        let (timestamp, rest) = fixed::scalar::<u64>(rest)?;
        let (extra_data, rest) = Cursor::read_event(rest)?;
        let (mix_hash, rest) = h256::H256::decode(rest)?;
        let (nonce, rest) = h64::H64::decode(rest)?;
        Ok((
            Self {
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
            },
            rest,
        ))
    }
}
