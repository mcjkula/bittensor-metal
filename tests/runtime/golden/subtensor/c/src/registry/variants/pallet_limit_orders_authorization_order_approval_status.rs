//! The type `Option`.

use runtime_interface::registry::variants::pallet_limit_orders_authorization_order_approval_status::OptionKind;

use crate::registry::pallet_limit_orders::order_status::OrderStatusRecord;

/// The fixed C fields of the `Some` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Some {
    /// The `value` field of this event.
    pub value: OrderStatusRecord,
}

const _: () =
    assert!(size_of::<Some>() == 16 && align_of::<Some>() == 8, "the initialized payload");

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `Some` payload.
    pub some: Some,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; 16],
}

const _: () = assert!(
    size_of::<Payload>() == 16 && align_of::<Payload>() == 8,
    "the shared storage of the alternatives"
);

/// The C representation of the tagged value.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct OptionKindRecord {
    /// The SCALE variant index.
    pub kind: u8,
    /// The initialized bytes before the payload.
    pub padding: [u8; 7],
    /// The selected variant payload.
    pub value: Payload,
}

const _: () = assert!(
    size_of::<OptionKindRecord>() == 24
        && align_of::<OptionKindRecord>() == 8
        && core::mem::offset_of!(OptionKindRecord, value) == 8,
    "the tag and aligned payload"
);

impl From<OptionKind> for OptionKindRecord {
    fn from(event: OptionKind) -> Self {
        let (kind, value) = match event {
            OptionKind::None => (0, Payload { inactive: [0; 16] }),
            OptionKind::Some { value } => {
                (1, Payload { some: Some { value: OrderStatusRecord::from(value) } })
            }
        };
        Self { kind, padding: [0; 7], value }
    }
}
