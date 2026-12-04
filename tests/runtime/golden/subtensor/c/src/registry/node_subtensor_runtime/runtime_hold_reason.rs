//! The type `node_subtensor_runtime.RuntimeHoldReason`.

use runtime_interface::registry::node_subtensor_runtime::runtime_hold_reason::RuntimeHoldReason;
use runtime_interface::registry::{pallet_contracts, pallet_preimage, pallet_safe_mode};

/// The fixed C fields of the `Preimage` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Preimage {
    /// The `value` field of this event.
    pub value: pallet_preimage::pallet::hold_reason::HoldReason,
}

const _: () =
    assert!(size_of::<Preimage>() == 1 && align_of::<Preimage>() == 1, "the initialized payload");

/// The fixed C fields of the `SafeMode` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct SafeMode {
    /// The `value` field of this event.
    pub value: pallet_safe_mode::pallet::hold_reason::HoldReason,
}

const _: () =
    assert!(size_of::<SafeMode>() == 1 && align_of::<SafeMode>() == 1, "the initialized payload");

/// The fixed C fields of the `Contracts` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Contracts {
    /// The `value` field of this event.
    pub value: pallet_contracts::pallet::hold_reason::HoldReason,
}

const _: () =
    assert!(size_of::<Contracts>() == 1 && align_of::<Contracts>() == 1, "the initialized payload");

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `Preimage` payload.
    pub preimage: Preimage,
    /// The `SafeMode` payload.
    pub safe_mode: SafeMode,
    /// The `Contracts` payload.
    pub contracts: Contracts,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; 1],
}

const _: () = assert!(
    size_of::<Payload>() == 1 && align_of::<Payload>() == 1,
    "the shared storage of the alternatives"
);

/// The C representation of the tagged value.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct RuntimeHoldReasonRecord {
    /// The SCALE variant index.
    pub kind: u8,
    /// The selected variant payload.
    pub value: Payload,
}

const _: () = assert!(
    size_of::<RuntimeHoldReasonRecord>() == 2
        && align_of::<RuntimeHoldReasonRecord>() == 1
        && core::mem::offset_of!(RuntimeHoldReasonRecord, value) == 1,
    "the tag and aligned payload"
);

impl From<RuntimeHoldReason> for RuntimeHoldReasonRecord {
    fn from(event: RuntimeHoldReason) -> Self {
        let (kind, value) = match event {
            RuntimeHoldReason::Preimage { value } => (14, Payload { preimage: Preimage { value } }),
            RuntimeHoldReason::SafeMode { value } => {
                (20, Payload { safe_mode: SafeMode { value } })
            }
            RuntimeHoldReason::Contracts { value } => {
                (29, Payload { contracts: Contracts { value } })
            }
        };
        Self { kind, value }
    }
}
