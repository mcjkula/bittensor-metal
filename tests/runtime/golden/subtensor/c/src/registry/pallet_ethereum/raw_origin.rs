//! The type `pallet_ethereum.RawOrigin`.

use runtime_interface::registry::pallet_ethereum::raw_origin::RawOrigin;
use runtime_interface::registry::primitive_types::h160;

/// The fixed C fields of the `EthereumTransaction` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct EthereumTransaction {
    /// The `value` field of this event.
    pub value: h160::H160,
}

const _: () = assert!(
    size_of::<EthereumTransaction>() == 20 && align_of::<EthereumTransaction>() == 1,
    "the initialized payload"
);

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `EthereumTransaction` payload.
    pub ethereum_transaction: EthereumTransaction,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; 20],
}

const _: () = assert!(
    size_of::<Payload>() == 20 && align_of::<Payload>() == 1,
    "the shared storage of the alternatives"
);

/// The C representation of the tagged value.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct RawOriginRecord {
    /// The SCALE variant index.
    pub kind: u8,
    /// The selected variant payload.
    pub value: Payload,
}

const _: () = assert!(
    size_of::<RawOriginRecord>() == 21
        && align_of::<RawOriginRecord>() == 1
        && core::mem::offset_of!(RawOriginRecord, value) == 1,
    "the tag and aligned payload"
);

impl From<RawOrigin> for RawOriginRecord {
    fn from(event: RawOrigin) -> Self {
        let (kind, value) = match event {
            RawOrigin::EthereumTransaction { value } => {
                (0, Payload { ethereum_transaction: EthereumTransaction { value } })
            }
        };
        Self { kind, value }
    }
}
