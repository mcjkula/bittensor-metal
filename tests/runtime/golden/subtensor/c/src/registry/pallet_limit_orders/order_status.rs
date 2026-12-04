//! The type `pallet_limit_orders.OrderStatus`.

use runtime_interface::registry::pallet_limit_orders::order_status::OrderStatus;

/// The fixed C fields of the `PartiallyFilled` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct PartiallyFilled {
    /// The `value` field of this event.
    pub value: u64,
}

const _: () = assert!(
    size_of::<PartiallyFilled>() == 8 && align_of::<PartiallyFilled>() == 8,
    "the initialized payload"
);

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `PartiallyFilled` payload.
    pub partially_filled: PartiallyFilled,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; 8],
}

const _: () = assert!(
    size_of::<Payload>() == 8 && align_of::<Payload>() == 8,
    "the shared storage of the alternatives"
);

/// The C representation of the tagged value.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct OrderStatusRecord {
    /// The SCALE variant index.
    pub kind: u8,
    /// The initialized bytes before the payload.
    pub padding: [u8; 7],
    /// The selected variant payload.
    pub value: Payload,
}

const _: () = assert!(
    size_of::<OrderStatusRecord>() == 16
        && align_of::<OrderStatusRecord>() == 8
        && core::mem::offset_of!(OrderStatusRecord, value) == 8,
    "the tag and aligned payload"
);

impl From<OrderStatus> for OrderStatusRecord {
    fn from(event: OrderStatus) -> Self {
        let (kind, value) = match event {
            OrderStatus::Fulfilled => (0, Payload { inactive: [0; 8] }),
            OrderStatus::PartiallyFilled { value } => {
                (1, Payload { partially_filled: PartiallyFilled { value } })
            }
            OrderStatus::Cancelled => (2, Payload { inactive: [0; 8] }),
        };
        Self { kind, padding: [0; 7], value }
    }
}
