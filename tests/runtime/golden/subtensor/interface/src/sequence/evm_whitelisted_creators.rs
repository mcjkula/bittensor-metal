//! The decoded sequence `EVM.WhitelistedCreators`.

use crate::fixed;
use crate::registry::primitive_types::h160;
use crate::sequence::{self, Sequence};

/// A cursor over the decoded sequence `EVM.WhitelistedCreators`.
#[derive(Debug, Clone, Copy)]
pub struct Cursor<'input> {
    /// The unread items.
    items: Sequence<'input>,
}

impl<'input> Cursor<'input> {
    /// Validates the entire encoded sequence and opens a cursor over its items.
    pub fn decode(input: &'input [u8]) -> Result<Self, sequence::DecodeError<fixed::DecodeError>> {
        let items = Sequence::decode(input, None, h160::H160::decode)?;
        Ok(Self { items })
    }

    /// Returns the next item, or `None` at the end of the sequence.
    pub fn next_item(&mut self) -> Result<Option<h160::H160>, fixed::DecodeError> {
        self.items.next_item(h160::H160::decode)
    }
}
