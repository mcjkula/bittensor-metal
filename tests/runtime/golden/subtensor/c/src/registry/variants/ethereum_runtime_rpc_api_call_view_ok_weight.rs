//! The type `Option`.

use runtime_interface::registry::variants::ethereum_runtime_rpc_api_call_view_ok_weight::OptionKind;

use crate::registry::fp_evm::weight::WeightRecord;

/// The fixed C fields of the `Some` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Some {
    /// The `value` field of this event.
    pub value: WeightRecord,
}

const _: () =
    assert!(size_of::<Some>() == 64 && align_of::<Some>() == 8, "the initialized payload");

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `Some` payload.
    pub some: Some,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; 64],
}

const _: () = assert!(
    size_of::<Payload>() == 64 && align_of::<Payload>() == 8,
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
    size_of::<OptionKindRecord>() == 72
        && align_of::<OptionKindRecord>() == 8
        && core::mem::offset_of!(OptionKindRecord, value) == 8,
    "the tag and aligned payload"
);

impl From<OptionKind> for OptionKindRecord {
    fn from(event: OptionKind) -> Self {
        let (kind, value) = match event {
            OptionKind::None => (0, Payload { inactive: [0; 64] }),
            OptionKind::Some { value } => {
                (1, Payload { some: Some { value: WeightRecord::from(value) } })
            }
        };
        Self { kind, padding: [0; 7], value }
    }
}
