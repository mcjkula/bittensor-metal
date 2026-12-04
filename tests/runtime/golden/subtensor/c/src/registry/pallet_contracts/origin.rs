//! The type `pallet_contracts.Origin`.

use runtime_interface::registry::pallet_contracts::origin::Origin;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;

/// The fixed C fields of the `Signed` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Signed {
    /// The `value` field of this event.
    pub value: AccountId32,
}

const _: () =
    assert!(size_of::<Signed>() == 32 && align_of::<Signed>() == 1, "the initialized payload");

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `Signed` payload.
    pub signed: Signed,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; 32],
}

const _: () = assert!(
    size_of::<Payload>() == 32 && align_of::<Payload>() == 1,
    "the shared storage of the alternatives"
);

/// The C representation of the tagged value.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct OriginRecord {
    /// The SCALE variant index.
    pub kind: u8,
    /// The selected variant payload.
    pub value: Payload,
}

const _: () = assert!(
    size_of::<OriginRecord>() == 33
        && align_of::<OriginRecord>() == 1
        && core::mem::offset_of!(OriginRecord, value) == 1,
    "the tag and aligned payload"
);

impl From<Origin> for OriginRecord {
    fn from(event: Origin) -> Self {
        let (kind, value) = match event {
            Origin::Root => (0, Payload { inactive: [0; 32] }),
            Origin::Signed { value } => (1, Payload { signed: Signed { value } }),
        };
        Self { kind, value }
    }
}
