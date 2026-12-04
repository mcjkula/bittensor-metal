//! The type `pallet_shield.pallet.PendingExtrinsic`.

use runtime_interface::registry::pallet_shield::pallet::pending_extrinsic::PendingExtrinsic;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;

use crate::sequence::Cursor;

/// The fixed C fields of the `PendingExtrinsicRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct PendingExtrinsicRecord {
    /// The `who` field of this event.
    pub who: AccountId32,
    /// The `encrypted_call` field of this event.
    pub encrypted_call: Cursor<16>,
    /// The `submitted_at` field of this event.
    pub submitted_at: u32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 0 } else { 4 }],
}

const _: () = assert!(
    size_of::<PendingExtrinsicRecord>() == if size_of::<usize>() == 4 { 56 } else { 80 }
        && align_of::<PendingExtrinsicRecord>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

impl From<PendingExtrinsic<'_>> for PendingExtrinsicRecord {
    fn from(decoded: PendingExtrinsic<'_>) -> Self {
        let PendingExtrinsic { who, encrypted_call, submitted_at } = decoded;
        Self {
            who,
            encrypted_call: Cursor::<16>::start_counted(&encrypted_call.remaining()),
            submitted_at,
            padding: [0; if size_of::<usize>() == 4 { 0 } else { 4 }],
        }
    }
}
