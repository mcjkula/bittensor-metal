//! The type `pallet_limit_orders.authorization.AccountOrderApprovals`.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_limit_orders::authorization::order_approval::OrderApproval;

/// The decoded fields of `pallet_limit_orders.authorization.AccountOrderApprovals`.
#[derive(Debug, Clone, Copy)]
pub struct PalletLimitOrdersAuthorizationAccountOrderApprovalsOrdersFieldsItem {
    /// The `field_0` field of this event.
    pub field_0: u64,
    /// The `field_1` field of this event.
    pub field_1: OrderApproval,
}

impl PalletLimitOrdersAuthorizationAccountOrderApprovalsOrdersFieldsItem {
    /// Reads the fields of this composite in SCALE order.
    pub fn read(rest: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (field_0, rest) = fixed::scalar::<u64>(rest)?;
        let (field_1, rest) = OrderApproval::read(rest)?;
        Ok((Self { field_0, field_1 }, rest))
    }
}
