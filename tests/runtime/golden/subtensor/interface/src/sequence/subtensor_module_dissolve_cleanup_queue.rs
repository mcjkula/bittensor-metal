//! The decoded sequence `SubtensorModule.DissolveCleanupQueue`.

use crate::fixed;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;
use crate::sequence::{self, Sequence};

/// A cursor over the decoded sequence `SubtensorModule.DissolveCleanupQueue`.
#[derive(Debug, Clone, Copy)]
pub struct Cursor<'input> {
    /// The unread items.
    items: Sequence<'input>,
}

impl<'input> Cursor<'input> {
    /// Validates the entire encoded sequence and opens a cursor over its items.
    pub fn decode(input: &'input [u8]) -> Result<Self, sequence::DecodeError<fixed::DecodeError>> {
        let items = Sequence::decode(input, None, NetUid::decode)?;
        Ok(Self { items })
    }

    /// Returns the next item, or `None` at the end of the sequence.
    pub fn next_item(&mut self) -> Result<Option<NetUid>, fixed::DecodeError> {
        self.items.next_item(NetUid::decode)
    }
}
