//! The decoded sequence `Balances.Holds`.

use crate::fixed;
use crate::registry::items::balances_holds_item::IdAmount;
use crate::sequence::{self, Sequence};

/// A cursor over the decoded sequence `Balances.Holds`.
#[derive(Debug, Clone, Copy)]
pub struct Cursor<'input> {
    /// The unread items.
    items: Sequence<'input>,
}

impl<'input> Cursor<'input> {
    /// Validates the entire encoded sequence and opens a cursor over its items.
    pub fn decode(input: &'input [u8]) -> Result<Self, sequence::DecodeError<fixed::DecodeError>> {
        let items = Sequence::decode(input, None, IdAmount::read)?;
        Ok(Self { items })
    }

    /// Returns the next item, or `None` at the end of the sequence.
    pub fn next_item(&mut self) -> Result<Option<IdAmount>, fixed::DecodeError> {
        self.items.next_item(IdAmount::read)
    }
}
