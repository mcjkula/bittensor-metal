//! The type `Option`.

use runtime_interface::registry::variants::pallet_subtensor_rpc_info_metagraph_selective_metagraph_identity::OptionKind;

use crate::registry::variants::pallet_subtensor_pallet_event_view_network_registration_queued_identity;

/// The fixed C fields of the `Some` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Some {
    /// The `value` field of this event.
    pub value:
        pallet_subtensor_pallet_event_view_network_registration_queued_identity::OptionKindRecord,
}

const _: () = assert!(
    size_of::<Some>() == if size_of::<usize>() == 4 { 164 } else { 328 }
        && align_of::<Some>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `Some` payload.
    pub some: Some,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; if size_of::<usize>() == 4 { 164 } else { 328 }],
}

const _: () = assert!(
    size_of::<Payload>() == if size_of::<usize>() == 4 { 164 } else { 328 }
        && align_of::<Payload>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the shared storage of the alternatives"
);

/// The C representation of the tagged value.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct OptionKindRecord {
    /// The SCALE variant index.
    pub kind: u8,
    /// The initialized bytes before the payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 3 } else { 7 }],
    /// The selected variant payload.
    pub value: Payload,
}

const _: () = assert!(
    size_of::<OptionKindRecord>() == if size_of::<usize>() == 4 { 168 } else { 336 }
        && align_of::<OptionKindRecord>() == if size_of::<usize>() == 4 { 4 } else { 8 }
        && core::mem::offset_of!(OptionKindRecord, value)
            == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the tag and aligned payload"
);

impl From<OptionKind<'_>> for OptionKindRecord {
    fn from(event: OptionKind<'_>) -> Self {
        let (kind, value) = match event {
            OptionKind::None => (0, Payload { inactive: [0; if size_of::<usize>() == 4 { 164 } else { 328 }] }),
            OptionKind::Some { value } => (1, Payload { some: Some { value: pallet_subtensor_pallet_event_view_network_registration_queued_identity::OptionKindRecord::from(value),  } }),
        };
        Self { kind, padding: [0; if size_of::<usize>() == 4 { 3 } else { 7 }], value }
    }
}
