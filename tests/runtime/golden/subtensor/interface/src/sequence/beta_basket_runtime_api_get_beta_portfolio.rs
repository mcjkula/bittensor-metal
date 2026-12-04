//! The decoded sequence `BetaBasketRuntimeApi.get_beta_portfolio`.

use crate::fixed;
use crate::registry::pallet_subtensor::rpc_info::basket_info::beta_position::BetaPosition;
use crate::sequence::{self, Sequence};

/// A cursor over the decoded sequence `BetaBasketRuntimeApi.get_beta_portfolio`.
#[derive(Debug, Clone, Copy)]
pub struct Cursor<'input> {
    /// The unread items.
    items: Sequence<'input>,
}

impl<'input> Cursor<'input> {
    /// Validates the entire encoded sequence and opens a cursor over its items.
    pub fn decode(input: &'input [u8]) -> Result<Self, sequence::DecodeError<fixed::DecodeError>> {
        let items = Sequence::decode(input, None, BetaPosition::decode)?;
        Ok(Self { items })
    }

    /// Returns the next item, or `None` at the end of the sequence.
    pub fn next_item(&mut self) -> Result<Option<BetaPosition>, fixed::DecodeError> {
        self.items.next_item(BetaPosition::decode)
    }
}
