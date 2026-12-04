//! The type `SubtensorModule.CRV3WeightCommits`.

use crate::fixed::{self, DecodeError};
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::sequence::system_extrinsic_data::Cursor;

/// The decoded fields of `SubtensorModule.CRV3WeightCommits`.
#[derive(Debug, Clone, Copy)]
pub struct SubtensorModuleCrv3WeightCommitsItem<'input> {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: Cursor<'input>,
    /// The `field_2` field of this event.
    pub field_2: u64,
}

impl<'input> SubtensorModuleCrv3WeightCommitsItem<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (field_0, rest) = AccountId32::decode(rest)?;
        let (field_1, rest) = Cursor::read_event(rest)?;
        let (field_2, rest) = fixed::scalar::<u64>(rest)?;
        Ok((Self { field_0, field_1, field_2 }, rest))
    }
}
