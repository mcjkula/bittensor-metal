//! The decoded sequence `BlockBuilder.inherent_extrinsics`.

use scale::sequence::{self, SequenceError};

use crate::sequence::{DecodeError, Sequence};

/// A cursor over the decoded sequence `BlockBuilder.inherent_extrinsics`.
#[derive(Debug, Clone, Copy)]
pub struct Cursor<'input> {
    /// The unread items.
    items: Sequence<'input>,
}

impl<'input> Cursor<'input> {
    /// Validates the entire encoded sequence and opens a cursor over its items.
    pub fn decode(input: &'input [u8]) -> Result<Self, DecodeError<SequenceError>> {
        let items = Sequence::decode(input, None, sequence::decode_bytes)?;
        Ok(Self { items })
    }

    /// Returns the next item, or `None` at the end of the sequence.
    pub fn next_item(&mut self) -> Result<Option<&'input [u8]>, SequenceError> {
        self.items.next_item(sequence::decode_bytes)
    }
}
