//! The type `Option`.

use runtime_interface::registry::variants::subnet_info_runtime_api_get_subnet_emission_weights_v2::OptionKind;

use crate::registry::pallet_subtensor::rpc_info::subnet_info::subnet_emission_weights_info_v2::SubnetEmissionWeightsInfoV2Record;

/// The fixed C fields of the `Some` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Some {
    /// The `value` field of this event.
    pub value: SubnetEmissionWeightsInfoV2Record,
}

const _: () = assert!(
    size_of::<Some>() == if size_of::<usize>() == 4 { 104 } else { 152 } && align_of::<Some>() == 8,
    "the initialized payload"
);

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `Some` payload.
    pub some: Some,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; if size_of::<usize>() == 4 { 104 } else { 152 }],
}

const _: () = assert!(
    size_of::<Payload>() == if size_of::<usize>() == 4 { 104 } else { 152 }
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
    size_of::<OptionKindRecord>() == if size_of::<usize>() == 4 { 112 } else { 160 }
        && align_of::<OptionKindRecord>() == 8
        && core::mem::offset_of!(OptionKindRecord, value) == 8,
    "the tag and aligned payload"
);

impl From<OptionKind<'_>> for OptionKindRecord {
    fn from(event: OptionKind<'_>) -> Self {
        let (kind, value) = match event {
            OptionKind::None => {
                (0, Payload { inactive: [0; if size_of::<usize>() == 4 { 104 } else { 152 }] })
            }
            OptionKind::Some { value } => (
                1,
                Payload { some: Some { value: SubnetEmissionWeightsInfoV2Record::from(value) } },
            ),
        };
        Self { kind, padding: [0; 7], value }
    }
}
