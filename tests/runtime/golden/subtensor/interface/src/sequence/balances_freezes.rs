//! The decoded sequence `Balances.Freezes`.

use core::convert::Infallible;

use crate::fixed;
use crate::sequence::{self, Sequence};

/// A cursor over the decoded sequence `Balances.Freezes`.
#[derive(Debug, Clone, Copy)]
pub struct Cursor<'input> {
    /// The unread items.
    items: Sequence<'input>,
}

impl<'input> Cursor<'input> {
    /// Validates the entire encoded sequence and opens a cursor over its items.
    pub fn decode(input: &'input [u8]) -> Result<Self, sequence::DecodeError<fixed::DecodeError>> {
        let items = Sequence::decode(input, None, |_input| {
            Err::<(Infallible, &[u8]), _>(fixed::DecodeError::InvalidTag)
        })?;
        Ok(Self { items })
    }

    /// Returns the next item, or `None` at the end of the sequence.
    pub fn next_item(&mut self) -> Result<Option<Infallible>, fixed::DecodeError> {
        self.items.next_item(|_input| Err::<(Infallible, &[u8]), _>(fixed::DecodeError::InvalidTag))
    }
}
