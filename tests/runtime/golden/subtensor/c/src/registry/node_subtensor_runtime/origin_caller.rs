//! The type `node_subtensor_runtime.OriginCaller`.

use runtime_interface::registry::node_subtensor_runtime::origin_caller::OriginCaller;

use crate::registry::frame_support::dispatch;
use crate::registry::pallet_ethereum;

/// The fixed C fields of the `system` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct SystemOrigin {
    /// The `value` field of this event.
    pub value: dispatch::raw_origin::RawOriginRecord,
}

const _: () = assert!(
    size_of::<SystemOrigin>() == 33 && align_of::<SystemOrigin>() == 1,
    "the initialized payload"
);

/// The fixed C fields of the `Ethereum` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Ethereum {
    /// The `value` field of this event.
    pub value: pallet_ethereum::raw_origin::RawOriginRecord,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 12],
}

const _: () =
    assert!(size_of::<Ethereum>() == 33 && align_of::<Ethereum>() == 1, "the initialized payload");

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `system` payload.
    pub system: SystemOrigin,
    /// The `Ethereum` payload.
    pub ethereum: Ethereum,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; 33],
}

const _: () = assert!(
    size_of::<Payload>() == 33 && align_of::<Payload>() == 1,
    "the shared storage of the alternatives"
);

/// The C representation of the tagged value.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct OriginCallerRecord {
    /// The SCALE variant index.
    pub kind: u8,
    /// The selected variant payload.
    pub value: Payload,
}

const _: () = assert!(
    size_of::<OriginCallerRecord>() == 34
        && align_of::<OriginCallerRecord>() == 1
        && core::mem::offset_of!(OriginCallerRecord, value) == 1,
    "the tag and aligned payload"
);

impl From<OriginCaller> for OriginCallerRecord {
    fn from(event: OriginCaller) -> Self {
        let (kind, value) = match event {
            OriginCaller::SystemOrigin { value } => (
                0,
                Payload {
                    system: SystemOrigin {
                        value: dispatch::raw_origin::RawOriginRecord::from(value),
                    },
                },
            ),
            OriginCaller::Ethereum { value } => (
                21,
                Payload {
                    ethereum: Ethereum {
                        value: pallet_ethereum::raw_origin::RawOriginRecord::from(value),
                        padding: [0; 12],
                    },
                },
            ),
        };
        Self { kind, value }
    }
}
