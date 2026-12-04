//! The type `stp_shield.shielded_tx.ShieldedTransaction`.

use runtime_interface::registry::stp_shield::shielded_tx::shielded_transaction::view::ShieldedTransactionView;

use crate::sequence::Cursor;

/// The fixed C fields of the `ShieldedTransactionViewRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct ShieldedTransactionViewRecord {
    /// The `key_hash` field of this event.
    pub key_hash: [u8; 16],
    /// The `kem_ct` field of this event.
    pub kem_ct: Cursor<16>,
    /// The `aead_ct` field of this event.
    pub aead_ct: Cursor<16>,
    /// The `nonce` field of this event.
    pub nonce: [u8; 24],
}

const _: () = assert!(
    size_of::<ShieldedTransactionViewRecord>() == if size_of::<usize>() == 4 { 80 } else { 120 }
        && align_of::<ShieldedTransactionViewRecord>()
            == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

impl From<ShieldedTransactionView<'_>> for ShieldedTransactionViewRecord {
    fn from(decoded: ShieldedTransactionView<'_>) -> Self {
        let ShieldedTransactionView { key_hash, kem_ct, aead_ct, nonce } = decoded;
        Self {
            key_hash,
            kem_ct: Cursor::<16>::start_counted(&kem_ct.remaining()),
            aead_ct: Cursor::<16>::start_counted(&aead_ct.remaining()),
            nonce,
        }
    }
}
