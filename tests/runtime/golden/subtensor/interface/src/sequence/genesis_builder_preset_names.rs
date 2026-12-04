//! The decoded sequence `GenesisBuilder.preset_names`.

use scale::sequence::{self, StrError};

use crate::sequence::{DecodeError, Sequence};

/// A cursor over the decoded sequence `GenesisBuilder.preset_names`.
#[derive(Debug, Clone, Copy)]
pub struct Cursor<'input> {
    /// The unread items.
    items: Sequence<'input>,
}

impl<'input> Cursor<'input> {
    /// Validates the entire encoded sequence and opens a cursor over its items.
    pub fn decode(input: &'input [u8]) -> Result<Self, DecodeError<StrError>> {
        let items = Sequence::decode(input, None, sequence::decode_str)?;
        Ok(Self { items })
    }

    /// Returns the next item, or `None` at the end of the sequence.
    pub fn next_item(&mut self) -> Result<Option<&'input str>, StrError> {
        self.items.next_item(sequence::decode_str)
    }
}
