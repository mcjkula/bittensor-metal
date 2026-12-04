//! The runtime API method `ShieldApi::try_unshield_tx`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::stp_shield::shielded_tx::shielded_transaction::ShieldedTransaction;
use crate::sequence::output::{self, DecodedSequence, SequenceError};

/// The input of `ShieldApi::try_unshield_tx`.
#[derive(Debug, Clone, Copy)]
pub struct Input<'input> {
    /// The field `dec_key_bytes`, of type `Vec<u8>`.
    pub dec_key_bytes: &'input [u8],
    /// The field `shielded_tx`, of type `stp_shield::shielded_tx::ShieldedTransaction`.
    pub shielded_tx: ShieldedTransaction<'input>,
}

impl Encode for Input<'_> {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 0;
        size = input::add(size, input::elements_len(self.dec_key_bytes.len(), 1)?)?;
        size = input::add(size, self.shielded_tx.encoded_len(lent)?)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = output;
        rest = input::write_prefix(self.dec_key_bytes.len(), rest)?;
        rest = input::write_bytes(self.dec_key_bytes, rest)?;
        rest = self.shielded_tx.write(rest)?;
        Ok(rest)
    }
}

/// Decodes the complete result of `ShieldApi::try_unshield_tx`.
pub fn decode(encoded: &[u8]) -> Result<Option<DecodedSequence<'_>>, SequenceError> {
    output::decode_optional_bytes(encoded)
}
