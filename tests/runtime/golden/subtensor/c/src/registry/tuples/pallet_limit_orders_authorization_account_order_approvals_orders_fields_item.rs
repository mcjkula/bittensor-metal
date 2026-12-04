//! The type `pallet_limit_orders.authorization.AccountOrderApprovals`.

use runtime_interface::registry::tuples::pallet_limit_orders_authorization_account_order_approvals_orders_fields_item::PalletLimitOrdersAuthorizationAccountOrderApprovalsOrdersFieldsItem;

use crate::registry::pallet_limit_orders::authorization::order_approval::OrderApprovalRecord;

/// The fixed C fields of the
/// `PalletLimitOrdersAuthorizationAccountOrderApprovalsOrdersFieldsItemRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct PalletLimitOrdersAuthorizationAccountOrderApprovalsOrdersFieldsItemRecord {
    /// The `field_0` field of this event.
    pub field_0: u64,
    /// The `field_1` field of this event.
    pub field_1: OrderApprovalRecord,
}

const _: () = assert!(
    size_of::<PalletLimitOrdersAuthorizationAccountOrderApprovalsOrdersFieldsItemRecord>() == 136
        && align_of::<PalletLimitOrdersAuthorizationAccountOrderApprovalsOrdersFieldsItemRecord>()
            == 8,
    "the initialized payload"
);

impl From<PalletLimitOrdersAuthorizationAccountOrderApprovalsOrdersFieldsItem>
    for PalletLimitOrdersAuthorizationAccountOrderApprovalsOrdersFieldsItemRecord
{
    fn from(decoded: PalletLimitOrdersAuthorizationAccountOrderApprovalsOrdersFieldsItem) -> Self {
        let PalletLimitOrdersAuthorizationAccountOrderApprovalsOrdersFieldsItem {
            field_0,
            field_1,
        } = decoded;
        Self { field_0, field_1: OrderApprovalRecord::from(field_1) }
    }
}
