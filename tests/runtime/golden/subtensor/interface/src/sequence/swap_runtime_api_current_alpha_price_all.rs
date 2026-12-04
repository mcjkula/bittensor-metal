//! The decoded sequence `SwapRuntimeApi.current_alpha_price_all`.

use crate::fixed;
use crate::registry::pallet_subtensor_swap_runtime_api::subnet_price::SubnetPrice;
use crate::sequence::{self, Sequence};

/// A cursor over the decoded sequence `SwapRuntimeApi.current_alpha_price_all`.
#[derive(Debug, Clone, Copy)]
pub struct Cursor<'input> {
    /// The unread items.
    items: Sequence<'input>,
}

impl<'input> Cursor<'input> {
    /// Validates the entire encoded sequence and opens a cursor over its items.
    pub fn decode(input: &'input [u8]) -> Result<Self, sequence::DecodeError<fixed::DecodeError>> {
        let items = Sequence::decode(input, None, SubnetPrice::decode)?;
        Ok(Self { items })
    }

    /// Returns the next item, or `None` at the end of the sequence.
    pub fn next_item(&mut self) -> Result<Option<SubnetPrice>, fixed::DecodeError> {
        self.items.next_item(SubnetPrice::decode)
    }
}
