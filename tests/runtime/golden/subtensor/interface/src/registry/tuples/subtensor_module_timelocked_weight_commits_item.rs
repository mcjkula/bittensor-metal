//! The type `SubtensorModule.TimelockedWeightCommits`.

use crate::fixed::{self, DecodeError};
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::sequence::system_extrinsic_data::Cursor;

/// The decoded fields of `SubtensorModule.TimelockedWeightCommits`.
#[derive(Debug, Clone, Copy)]
pub struct SubtensorModuleTimelockedWeightCommitsItem<'input> {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: u64,
    /// The `field_2` field of this event.
    pub field_2: Cursor<'input>,
    /// The `field_3` field of this event.
    pub field_3: u64,
}

impl<'input> SubtensorModuleTimelockedWeightCommitsItem<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (field_0, rest) = AccountId32::decode(rest)?;
        let (field_1, rest) = fixed::scalar::<u64>(rest)?;
        let (field_2, rest) = Cursor::read_event(rest)?;
        let (field_3, rest) = fixed::scalar::<u64>(rest)?;
        Ok((Self { field_0, field_1, field_2, field_3 }, rest))
    }
}
