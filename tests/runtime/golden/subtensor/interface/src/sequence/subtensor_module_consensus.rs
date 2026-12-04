//! The decoded sequence `SubtensorModule.Consensus`.

use crate::fixed;
use crate::registry::sp_arithmetic::per_things::per_u16::PerU16;
use crate::sequence::{self, Sequence};

/// A cursor over the decoded sequence `SubtensorModule.Consensus`.
#[derive(Debug, Clone, Copy)]
pub struct Cursor<'input> {
    /// The unread items.
    items: Sequence<'input>,
}

impl<'input> Cursor<'input> {
    /// Validates the entire encoded sequence and opens a cursor over its items.
    pub fn decode(input: &'input [u8]) -> Result<Self, sequence::DecodeError<fixed::DecodeError>> {
        let items = Sequence::decode(input, None, PerU16::decode)?;
        Ok(Self { items })
    }

    /// Returns the next item, or `None` at the end of the sequence.
    pub fn next_item(&mut self) -> Result<Option<PerU16>, fixed::DecodeError> {
        self.items.next_item(PerU16::decode)
    }
}
