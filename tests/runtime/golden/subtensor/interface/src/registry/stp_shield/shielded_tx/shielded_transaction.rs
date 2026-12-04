//! The types of the scale-info module `stp_shield::shielded_tx::shielded_transaction`.

use crate::input::{self, Encode, EncodeError, Lend};

pub mod view;

/// The input of `stp_shield.shielded_tx.ShieldedTransaction`.
#[derive(Debug, Clone, Copy)]
pub struct ShieldedTransaction<'input> {
    /// The field `key_hash`, of type `[u8; 16]`.
    pub key_hash: [u8; 16],
    /// The field `kem_ct`, of type `Vec<u8>`.
    pub kem_ct: &'input [u8],
    /// The field `aead_ct`, of type `Vec<u8>`.
    pub aead_ct: &'input [u8],
    /// The field `nonce`, of type `[u8; 24]`.
    pub nonce: [u8; 24],
}

impl Encode for ShieldedTransaction<'_> {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 0;
        size = input::add(size, input::array_len(16, 1)?)?;
        size = input::add(size, input::elements_len(self.kem_ct.len(), 1)?)?;
        size = input::add(size, input::elements_len(self.aead_ct.len(), 1)?)?;
        size = input::add(size, input::array_len(24, 1)?)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = output;
        rest = input::write_bytes(&self.key_hash, rest)?;
        rest = input::write_prefix(self.kem_ct.len(), rest)?;
        rest = input::write_bytes(self.kem_ct, rest)?;
        rest = input::write_prefix(self.aead_ct.len(), rest)?;
        rest = input::write_bytes(self.aead_ct, rest)?;
        rest = input::write_bytes(&self.nonce, rest)?;
        Ok(rest)
    }
}
