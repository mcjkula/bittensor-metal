//! The type `pallet_limit_orders.authorization.OrderApproval`.

use runtime_interface::registry::pallet_limit_orders::authorization::order_approval::OrderApproval;
use runtime_interface::registry::primitive_types::h256;

use crate::registry::variants::pallet_limit_orders_authorization_order_approval_status::OptionKindRecord;

/// The fixed C fields of the `OrderApprovalRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct OrderApprovalRecord {
    /// The `id` field of this event.
    pub id: h256::H256,
    /// The `commitment` field of this event.
    pub commitment: [u8; 64],
    /// The `expiry` field of this event.
    pub expiry: u64,
    /// The `status` field of this event.
    pub status: OptionKindRecord,
}

const _: () = assert!(
    size_of::<OrderApprovalRecord>() == 128 && align_of::<OrderApprovalRecord>() == 8,
    "the initialized payload"
);

impl From<OrderApproval> for OrderApprovalRecord {
    fn from(decoded: OrderApproval) -> Self {
        let OrderApproval { id, commitment, expiry, status } = decoded;
        Self { id, commitment, expiry, status: OptionKindRecord::from(status) }
    }
}
