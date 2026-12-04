//! The C layout `BittensorMetalNodeSubtensorPalletLimitOrdersOrderStatus`.

use runtime_interface::registry::pallet_limit_orders::order_status;

/// The frozen C carrier `BittensorMetalNodeSubtensorPalletLimitOrdersOrderStatus`.
#[repr(C)]
pub struct OrderStatus {
    /// The SCALE tag.
    pub kind: u8,
    /// The initialized alignment bytes.
    pub padding: [u8; 7],
    /// The payload in C field order, zero when inactive.
    pub value: [u64; 1],
}

const _: () = assert!(
    size_of::<OrderStatus>() == 16
        && align_of::<OrderStatus>() == 8
        && core::mem::offset_of!(OrderStatus, value) == 8,
    "the C tag and aligned payload"
);

impl From<order_status::OrderStatus> for OrderStatus {
    fn from(decoded: order_status::OrderStatus) -> Self {
        let (kind, value) = match decoded {
            order_status::OrderStatus::Fulfilled => (0, [0; 1]),
            order_status::OrderStatus::PartiallyFilled { value } => (1, [value]),
            order_status::OrderStatus::Cancelled => (2, [0; 1]),
        };
        Self { kind, padding: [0; 7], value }
    }
}
