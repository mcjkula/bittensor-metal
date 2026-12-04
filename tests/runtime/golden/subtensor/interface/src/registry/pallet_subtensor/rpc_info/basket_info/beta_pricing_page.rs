//! The type `pallet_subtensor.rpc_info.basket_info.BetaPricingPage`.

use crate::fixed::DecodeError;
use crate::registry::sp_core::crypto::account_id32::{self, AccountId32};
use crate::sequence::pallet_subtensor_rpc_info_basket_info_beta_pricing_page_pricing::Cursor;

/// The decoded fields of `pallet_subtensor.rpc_info.basket_info.BetaPricingPage`.
#[derive(Debug, Clone, Copy)]
pub struct BetaPricingPage<'input> {
    /// The `pricing` field of this event.
    pub pricing: Cursor<'input>,
    /// The `next` field of this event.
    pub next: Option<AccountId32>,
}

impl<'input> BetaPricingPage<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (pricing, rest) = Cursor::read_event(rest)?;
        let (next, rest) = account_id32::read_optional(rest)?;
        Ok((Self { pricing, next }, rest))
    }
}
