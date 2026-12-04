//! The type `Option`.

use runtime_interface::registry::variants::gamma_runtime_api_get_gamma_deposit::OptionKind;

use crate::registry::pallet_subtensor::rpc_info::gamma_info::gamma_deposit::GammaDepositRecord;

/// The fixed C fields of the `Some` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Some {
    /// The `value` field of this event.
    pub value: GammaDepositRecord,
}

const _: () =
    assert!(size_of::<Some>() == 120 && align_of::<Some>() == 8, "the initialized payload");

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `Some` payload.
    pub some: Some,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; 120],
}

const _: () = assert!(
    size_of::<Payload>() == 120 && align_of::<Payload>() == 8,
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
    size_of::<OptionKindRecord>() == 128
        && align_of::<OptionKindRecord>() == 8
        && core::mem::offset_of!(OptionKindRecord, value) == 8,
    "the tag and aligned payload"
);

impl From<OptionKind> for OptionKindRecord {
    fn from(event: OptionKind) -> Self {
        let (kind, value) = match event {
            OptionKind::None => (0, Payload { inactive: [0; 120] }),
            OptionKind::Some { value } => {
                (1, Payload { some: Some { value: GammaDepositRecord::from(value) } })
            }
        };
        Self { kind, padding: [0; 7], value }
    }
}
