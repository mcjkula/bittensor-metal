//! The type `pallet_shield.pallet.PendingExtrinsic`.

use crate::fixed::{self, DecodeError};
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::sequence::system_extrinsic_data::Cursor;

/// The decoded fields of `pallet_shield.pallet.PendingExtrinsic`.
#[derive(Debug, Clone, Copy)]
pub struct PendingExtrinsic<'input> {
    /// The `who` field of this event.
    pub who: AccountId32,
    /// The `encrypted_call` field of this event.
    pub encrypted_call: Cursor<'input>,
    /// The `submitted_at` field of this event.
    pub submitted_at: u32,
}

impl<'input> PendingExtrinsic<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (who, rest) = AccountId32::decode(rest)?;
        let (encrypted_call, rest) = Cursor::read_event(rest)?;
        let (submitted_at, rest) = fixed::scalar::<u32>(rest)?;
        Ok((Self { who, encrypted_call, submitted_at }, rest))
    }
}
