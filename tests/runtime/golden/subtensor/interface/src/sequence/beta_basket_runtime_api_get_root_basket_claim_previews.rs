//! The decoded sequence `BetaBasketRuntimeApi.get_root_basket_claim_previews`.

use crate::fixed;
use crate::registry::pallet_subtensor::rpc_info::basket_info::basket_claim_preview::BasketClaimPreview;
use crate::sequence::{self, Sequence};

/// A cursor over the decoded sequence `BetaBasketRuntimeApi.get_root_basket_claim_previews`.
#[derive(Debug, Clone, Copy)]
pub struct Cursor<'input> {
    /// The unread items.
    items: Sequence<'input>,
}

impl<'input> Cursor<'input> {
    /// Validates the entire encoded sequence and opens a cursor over its items.
    pub fn decode(input: &'input [u8]) -> Result<Self, sequence::DecodeError<fixed::DecodeError>> {
        let items = Sequence::decode(input, None, BasketClaimPreview::decode)?;
        Ok(Self { items })
    }

    /// Returns the next item, or `None` at the end of the sequence.
    pub fn next_item(&mut self) -> Result<Option<BasketClaimPreview>, fixed::DecodeError> {
        self.items.next_item(BasketClaimPreview::decode)
    }
}
