//! The type `stp_shield.shielded_tx.ShieldedTransaction`.

use crate::fixed::{self, DecodeError};
use crate::sequence::system_extrinsic_data::Cursor;

/// The decoded fields of `stp_shield.shielded_tx.ShieldedTransaction`.
#[derive(Debug, Clone, Copy)]
pub struct ShieldedTransactionView<'input> {
    /// The `key_hash` field of this event.
    pub key_hash: [u8; 16],
    /// The `kem_ct` field of this event.
    pub kem_ct: Cursor<'input>,
    /// The `aead_ct` field of this event.
    pub aead_ct: Cursor<'input>,
    /// The `nonce` field of this event.
    pub nonce: [u8; 24],
}

impl<'input> ShieldedTransactionView<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (key_hash, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 16])?;
        let (kem_ct, rest) = Cursor::read_event(rest)?;
        let (aead_ct, rest) = Cursor::read_event(rest)?;
        let (nonce, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 24])?;
        Ok((Self { key_hash, kem_ct, aead_ct, nonce }, rest))
    }
}
