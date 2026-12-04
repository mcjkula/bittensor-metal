//! The type `Option`.

use runtime_interface::registry::variants::subnet_info_runtime_api_get_subnet_info::OptionKind;

use crate::registry::pallet_subtensor::rpc_info::subnet_info::subnet::SubnetRecord;

/// The fixed C fields of the `Some` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Some {
    /// The `value` field of this event.
    pub value: SubnetRecord,
}

const _: () = assert!(
    size_of::<Some>() == if size_of::<usize>() == 4 { 112 } else { 136 } && align_of::<Some>() == 8,
    "the initialized payload"
);

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `Some` payload.
    pub some: Some,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; if size_of::<usize>() == 4 { 112 } else { 136 }],
}

const _: () = assert!(
    size_of::<Payload>() == if size_of::<usize>() == 4 { 112 } else { 136 }
        && align_of::<Payload>() == 8,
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
    size_of::<OptionKindRecord>() == if size_of::<usize>() == 4 { 120 } else { 144 }
        && align_of::<OptionKindRecord>() == 8
        && core::mem::offset_of!(OptionKindRecord, value) == 8,
    "the tag and aligned payload"
);

impl From<OptionKind<'_>> for OptionKindRecord {
    fn from(event: OptionKind<'_>) -> Self {
        let (kind, value) = match event {
            OptionKind::None => {
                (0, Payload { inactive: [0; if size_of::<usize>() == 4 { 112 } else { 136 }] })
            }
            OptionKind::Some { value } => {
                (1, Payload { some: Some { value: SubnetRecord::from(value) } })
            }
        };
        Self { kind, padding: [0; 7], value }
    }
}
