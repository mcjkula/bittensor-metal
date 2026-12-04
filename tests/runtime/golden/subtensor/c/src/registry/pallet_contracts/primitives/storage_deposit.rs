//! The type `pallet_contracts.primitives.StorageDeposit`.

use runtime_interface::registry::pallet_contracts::primitives::storage_deposit::StorageDeposit;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The fixed C fields of the `Refund` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Refund {
    /// The `value` field of this event.
    pub value: TaoBalance,
}

const _: () =
    assert!(size_of::<Refund>() == 8 && align_of::<Refund>() == 8, "the initialized payload");

/// The fixed C fields of the `Charge` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Charge {
    /// The `value` field of this event.
    pub value: TaoBalance,
}

const _: () =
    assert!(size_of::<Charge>() == 8 && align_of::<Charge>() == 8, "the initialized payload");

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `Refund` payload.
    pub refund: Refund,
    /// The `Charge` payload.
    pub charge: Charge,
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
pub struct StorageDepositRecord {
    /// The SCALE variant index.
    pub kind: u8,
    /// The initialized bytes before the payload.
    pub padding: [u8; 7],
    /// The selected variant payload.
    pub value: Payload,
}

const _: () = assert!(
    size_of::<StorageDepositRecord>() == 16
        && align_of::<StorageDepositRecord>() == 8
        && core::mem::offset_of!(StorageDepositRecord, value) == 8,
    "the tag and aligned payload"
);

impl From<StorageDeposit> for StorageDepositRecord {
    fn from(event: StorageDeposit) -> Self {
        let (kind, value) = match event {
            StorageDeposit::Refund { value } => (0, Payload { refund: Refund { value } }),
            StorageDeposit::Charge { value } => (1, Payload { charge: Charge { value } }),
        };
        Self { kind, padding: [0; 7], value }
    }
}
