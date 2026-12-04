//! The decoded sequence `sp_runtime.generic.digest.Digest`.

use crate::fixed;
use crate::sequence::output::SequenceError;
use crate::sequence::output::item::sp_runtime_generic_digest_digest_item::{self, Variant};
use crate::sequence::{self, Sequence};

/// A cursor over the decoded sequence `sp_runtime.generic.digest.Digest`.
#[derive(Debug, Clone, Copy)]
pub struct Cursor<'input> {
    /// The unread items.
    items: Sequence<'input>,
}

impl<'input> Cursor<'input> {
    /// Validates the entire encoded sequence and opens a cursor over its items.
    pub fn decode(input: &'input [u8]) -> Result<Self, sequence::DecodeError<SequenceError>> {
        let items = Sequence::decode(input, None, sp_runtime_generic_digest_digest_item::read)?;
        Ok(Self { items })
    }

    /// Reads the complete sequence at the front of this record.
    pub(crate) fn read_prefix(
        input: &'input [u8],
    ) -> Result<(Self, &'input [u8]), sequence::DecodeError<SequenceError>> {
        let (items, rest) =
            Sequence::read(input, None, sp_runtime_generic_digest_digest_item::read)?;
        Ok((Self { items }, rest))
    }

    /// Reads the counted sequence at the front of the event field.
    pub(crate) fn read_event(
        input: &'input [u8],
    ) -> Result<(Self, &'input [u8]), fixed::DecodeError> {
        Self::read_prefix(input).map_err(|failure| match failure {
            sequence::DecodeError::Length(error) => fixed::DecodeError::Compact(error),
            sequence::DecodeError::Item(error) => match error {
                SequenceError::Length(error) => fixed::DecodeError::Compact(error),
                SequenceError::Value(error) => fixed::DecodeError::Metadata(error),
                SequenceError::Bytes(error) => fixed::sequence_error(error),
                SequenceError::UnexpectedTrailingBytes => {
                    fixed::DecodeError::UnexpectedTrailingBytes
                }
                SequenceError::Item(error) => error,
            },
            sequence::DecodeError::UnexpectedTrailingBytes => {
                fixed::DecodeError::UnexpectedTrailingBytes
            }
        })
    }

    /// Returns the unread item count and its complete SCALE bytes.
    pub const fn remaining(&self) -> (usize, &'input [u8]) {
        (self.items.count, self.items.remaining)
    }

    /// Returns the next item, or `None` at the end of the sequence.
    pub fn next_item(&mut self) -> Result<Option<Variant<'input>>, SequenceError> {
        self.items.next_item(sp_runtime_generic_digest_digest_item::read)
    }
}
