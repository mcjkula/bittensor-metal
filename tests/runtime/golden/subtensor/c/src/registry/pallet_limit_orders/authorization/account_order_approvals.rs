//! The type `pallet_limit_orders.authorization.AccountOrderApprovals`.

use runtime_interface::registry::pallet_limit_orders::authorization::account_order_approvals::AccountOrderApprovals;

use crate::registry::variants::pallet_limit_orders_authorization_account_order_approvals_highest_nonce::OptionKindRecord;
use crate::sequence::Cursor;

/// The fixed C fields of the `AccountOrderApprovalsRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct AccountOrderApprovalsRecord {
    /// The `highest_nonce` field of this event.
    pub highest_nonce: OptionKindRecord,
    /// The `orders` field of this event.
    pub orders: Cursor<621>,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 4 } else { 0 }],
}

const _: () = assert!(
    size_of::<AccountOrderApprovalsRecord>() == if size_of::<usize>() == 4 { 40 } else { 56 }
        && align_of::<AccountOrderApprovalsRecord>() == 8,
    "the initialized payload"
);

impl From<AccountOrderApprovals<'_>> for AccountOrderApprovalsRecord {
    fn from(decoded: AccountOrderApprovals<'_>) -> Self {
        let AccountOrderApprovals { highest_nonce, orders } = decoded;
        Self {
            highest_nonce: OptionKindRecord::from(highest_nonce),
            orders: Cursor::<621>::start_counted(&orders.remaining()),
            padding: [0; if size_of::<usize>() == 4 { 4 } else { 0 }],
        }
    }
}
