//! The runtime API method `TaggedTransactionQueue::validate_transaction`.

use crate::fixed::{self, DecodeError};
use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::fp_self_contained::unchecked_extrinsic::UncheckedExtrinsic;
use crate::registry::primitive_types::h256;
use crate::registry::sp_runtime::transaction_validity::transaction_source::TransactionSource;
use crate::registry::variants::tagged_transaction_queue_validate_transaction::{self, ResultKind};

/// Decodes the complete SCALE result of `TaggedTransactionQueue::validate_transaction`.
pub fn decode(input: &[u8]) -> Result<ResultKind<'_>, DecodeError> {
    fixed::complete(input, tagged_transaction_queue_validate_transaction::read)
}
/// The input of `TaggedTransactionQueue::validate_transaction`.
#[derive(Debug, Clone, Copy)]
pub struct Input<'input> {
    /// The field `source`, of type `sp_runtime::transaction_validity::TransactionSource`.
    pub source: TransactionSource,
    /// The field `tx`, of type `fp_self_contained::unchecked_extrinsic::UncheckedExtrinsic`.
    pub tx: UncheckedExtrinsic<'input>,
    /// The field `block_hash`, of type `primitive_types::H256`.
    pub block_hash: h256::H256,
}

impl Encode for Input<'_> {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 0;
        size = input::add(size, self.source.encoded_len(lent)?)?;
        size = input::add(size, self.tx.encoded_len(lent)?)?;
        size = input::add(size, h256::H256::ENCODED_BYTES)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = output;
        rest = self.source.write(rest)?;
        rest = self.tx.write(rest)?;
        rest = self.block_hash.encode_into(rest).map_err(input::short)?;
        Ok(rest)
    }
}
