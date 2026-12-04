//! The decoded sequence `Aura.Authorities`.

use crate::fixed;
use crate::registry::sp_consensus_aura::sr25519::app_sr25519::public::Public;
use crate::sequence::{self, Sequence};

/// A cursor over the decoded sequence `Aura.Authorities`.
#[derive(Debug, Clone, Copy)]
pub struct Cursor<'input> {
    /// The unread items.
    items: Sequence<'input>,
}

impl<'input> Cursor<'input> {
    /// Validates the entire encoded sequence and opens a cursor over its items.
    pub fn decode(input: &'input [u8]) -> Result<Self, sequence::DecodeError<fixed::DecodeError>> {
        let items = Sequence::decode(input, None, Public::decode)?;
        Ok(Self { items })
    }

    /// Returns the next item, or `None` at the end of the sequence.
    pub fn next_item(&mut self) -> Result<Option<Public>, fixed::DecodeError> {
        self.items.next_item(Public::decode)
    }
}
