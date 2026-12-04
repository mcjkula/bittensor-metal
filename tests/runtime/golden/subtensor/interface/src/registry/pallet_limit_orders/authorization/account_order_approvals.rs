//! The type `pallet_limit_orders.authorization.AccountOrderApprovals`.

use crate::fixed::DecodeError;
use crate::registry::variants::pallet_limit_orders_authorization_account_order_approvals_highest_nonce::{self, OptionKind};
use crate::sequence::pallet_limit_orders_authorization_account_order_approvals_orders_fields::Cursor;

/// The decoded fields of `pallet_limit_orders.authorization.AccountOrderApprovals`.
#[derive(Debug, Clone, Copy)]
pub struct AccountOrderApprovals<'input> {
    /// The `highest_nonce` field of this event.
    pub highest_nonce: OptionKind,
    /// The `orders` field of this event.
    pub orders: Cursor<'input>,
}

impl<'input> AccountOrderApprovals<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (highest_nonce, rest) =
            pallet_limit_orders_authorization_account_order_approvals_highest_nonce::read(rest)?;
        let (orders, rest) = Cursor::read_event(rest)?;
        Ok((Self { highest_nonce, orders }, rest))
    }
}
