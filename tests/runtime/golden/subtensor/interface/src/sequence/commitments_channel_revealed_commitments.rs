//! The decoded sequence `Commitments.ChannelRevealedCommitments`.

use crate::fixed;
use crate::registry::tuples::commitments_channel_revealed_commitments_item::CommitmentsChannelRevealedCommitmentsItem;
use crate::sequence::{self, Sequence};

/// A cursor over the decoded sequence `Commitments.ChannelRevealedCommitments`.
#[derive(Debug, Clone, Copy)]
pub struct Cursor<'input> {
    /// The unread items.
    items: Sequence<'input>,
}

impl<'input> Cursor<'input> {
    /// Validates the entire encoded sequence and opens a cursor over its items.
    pub fn decode(input: &'input [u8]) -> Result<Self, sequence::DecodeError<fixed::DecodeError>> {
        let items = Sequence::decode(input, None, CommitmentsChannelRevealedCommitmentsItem::read)?;
        Ok(Self { items })
    }

    /// Returns the next item, or `None` at the end of the sequence.
    pub fn next_item(
        &mut self,
    ) -> Result<Option<CommitmentsChannelRevealedCommitmentsItem<'input>>, fixed::DecodeError> {
        self.items.next_item(CommitmentsChannelRevealedCommitmentsItem::read)
    }
}
