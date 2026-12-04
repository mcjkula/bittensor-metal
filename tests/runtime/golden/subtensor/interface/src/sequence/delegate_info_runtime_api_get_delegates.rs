//! The decoded sequence `DelegateInfoRuntimeApi.get_delegates`.

use crate::fixed;
use crate::registry::pallet_subtensor::rpc_info::delegate_info::delegate::Delegate;
use crate::sequence::{self, Sequence};

/// A cursor over the decoded sequence `DelegateInfoRuntimeApi.get_delegates`.
#[derive(Debug, Clone, Copy)]
pub struct Cursor<'input> {
    /// The unread items.
    items: Sequence<'input>,
}

impl<'input> Cursor<'input> {
    /// Validates the entire encoded sequence and opens a cursor over its items.
    pub fn decode(input: &'input [u8]) -> Result<Self, sequence::DecodeError<fixed::DecodeError>> {
        let items = Sequence::decode(input, None, Delegate::read)?;
        Ok(Self { items })
    }

    /// Returns the next item, or `None` at the end of the sequence.
    pub fn next_item(&mut self) -> Result<Option<Delegate<'input>>, fixed::DecodeError> {
        self.items.next_item(Delegate::read)
    }
}
