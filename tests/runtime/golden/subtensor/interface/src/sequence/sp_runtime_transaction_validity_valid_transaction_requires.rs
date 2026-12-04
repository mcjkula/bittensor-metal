//! The decoded sequence `TaggedTransactionQueue.validate_transaction`.

use scale::sequence::SequenceError;

use crate::fixed;
use crate::sequence::Sequence;

/// A cursor over the decoded sequence `TaggedTransactionQueue.validate_transaction`.
#[derive(Debug, Clone, Copy)]
pub struct Cursor<'input> {
    /// The unread items.
    items: Sequence<'input>,
}

impl<'input> Cursor<'input> {
    /// Validates the entire encoded sequence and opens a cursor over its items.
    pub fn decode(
        input: &'input [u8],
    ) -> Result<Self, crate::sequence::DecodeError<SequenceError>> {
        let items = Sequence::decode(input, None, scale::sequence::decode_bytes)?;
        Ok(Self { items })
    }

    /// Reads the complete sequence at the front of this record.
    pub(crate) fn read_prefix(
        input: &'input [u8],
    ) -> Result<(Self, &'input [u8]), crate::sequence::DecodeError<SequenceError>> {
        let (items, rest) = Sequence::read(input, None, scale::sequence::decode_bytes)?;
        Ok((Self { items }, rest))
    }

    /// Reads the counted sequence at the front of the event field.
    pub(crate) fn read_event(
        input: &'input [u8],
    ) -> Result<(Self, &'input [u8]), fixed::DecodeError> {
        Self::read_prefix(input).map_err(|failure| match failure {
            crate::sequence::DecodeError::Length(error) => fixed::DecodeError::Compact(error),
            crate::sequence::DecodeError::Item(error) => fixed::sequence_error(error),
            crate::sequence::DecodeError::UnexpectedTrailingBytes => {
                fixed::DecodeError::UnexpectedTrailingBytes
            }
        })
    }

    /// Returns the unread item count and its complete SCALE bytes.
    pub const fn remaining(&self) -> (usize, &'input [u8]) {
        (self.items.count, self.items.remaining)
    }

    /// Returns the next item, or `None` at the end of the sequence.
    pub fn next_item(&mut self) -> Result<Option<&'input [u8]>, SequenceError> {
        self.items.next_item(scale::sequence::decode_bytes)
    }
}
