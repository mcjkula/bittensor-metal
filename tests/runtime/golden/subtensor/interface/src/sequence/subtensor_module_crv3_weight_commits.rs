//! The decoded sequence `SubtensorModule.CRV3WeightCommits`.

use crate::fixed;
use crate::registry::tuples::subtensor_module_crv3_weight_commits_item::SubtensorModuleCrv3WeightCommitsItem;
use crate::sequence::{self, Sequence};

/// A cursor over the decoded sequence `SubtensorModule.CRV3WeightCommits`.
#[derive(Debug, Clone, Copy)]
pub struct Cursor<'input> {
    /// The unread items.
    items: Sequence<'input>,
}

impl<'input> Cursor<'input> {
    /// Validates the entire encoded sequence and opens a cursor over its items.
    pub fn decode(input: &'input [u8]) -> Result<Self, sequence::DecodeError<fixed::DecodeError>> {
        let items = Sequence::decode(input, None, SubtensorModuleCrv3WeightCommitsItem::read)?;
        Ok(Self { items })
    }

    /// Returns the next item, or `None` at the end of the sequence.
    pub fn next_item(
        &mut self,
    ) -> Result<Option<SubtensorModuleCrv3WeightCommitsItem<'input>>, fixed::DecodeError> {
        self.items.next_item(SubtensorModuleCrv3WeightCommitsItem::read)
    }
}
