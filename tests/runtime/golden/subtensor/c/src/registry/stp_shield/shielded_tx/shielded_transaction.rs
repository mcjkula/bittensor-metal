//! The types of the scale-info module `stp_shield::shielded_tx::shielded_transaction`.

use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::stp_shield::shielded_tx::shielded_transaction;

use crate::input::{Mirror, Sequence};

pub mod view;

/// The C layout of the input of `stp_shield.shielded_tx.ShieldedTransaction`
/// (`BittensorMetalNodeSubtensorStpShieldShieldedTxShieldedTransaction`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct ShieldedTransaction {
    /// The field `key_hash`, of type `[u8; 16]`.
    key_hash: [u8; 16],
    /// The field `kem_ct`, of type `Vec<u8>`.
    kem_ct: Sequence<u8>,
    /// The field `aead_ct`, of type `Vec<u8>`.
    aead_ct: Sequence<u8>,
    /// The field `nonce`, of type `[u8; 24]`.
    nonce: [u8; 24],
}

const _: () = assert!(
    size_of::<ShieldedTransaction>() == if cfg!(target_pointer_width = "64") { 72 } else { 56 },
    "`BittensorMetalNodeSubtensorStpShieldShieldedTxShieldedTransaction` is 72 bytes where a pointer is 8, and 56 where it is 4"
);
const _: () = assert!(
    align_of::<ShieldedTransaction>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorStpShieldShieldedTxShieldedTransaction` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for ShieldedTransaction {
    type Native<'call> = shielded_transaction::ShieldedTransaction<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        let key_hash = self.key_hash;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let kem_ct = unsafe { self.kem_ct.view(lent) }?;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let aead_ct = unsafe { self.aead_ct.view(lent) }?;
        let nonce = self.nonce;
        Ok(shielded_transaction::ShieldedTransaction { key_hash, kem_ct, aead_ct, nonce })
    }
}
