//! The type `Option`.

use runtime_interface::registry::variants::pallet_scheduler_scheduled_maybe_periodic::OptionKind;

/// The fixed C fields of the `Some` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Some {
    /// The `value` field of this event.
    pub value: [u32; 2],
}

const _: () = assert!(size_of::<Some>() == 8 && align_of::<Some>() == 4, "the initialized payload");

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `Some` payload.
    pub some: Some,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; 8],
}

const _: () = assert!(
    size_of::<Payload>() == 8 && align_of::<Payload>() == 4,
    "the shared storage of the alternatives"
);

/// The C representation of the tagged value.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct OptionKindRecord {
    /// The SCALE variant index.
    pub kind: u8,
    /// The initialized bytes before the payload.
    pub padding: [u8; 3],
    /// The selected variant payload.
    pub value: Payload,
}

const _: () = assert!(
    size_of::<OptionKindRecord>() == 12
        && align_of::<OptionKindRecord>() == 4
        && core::mem::offset_of!(OptionKindRecord, value) == 4,
    "the tag and aligned payload"
);

impl From<OptionKind> for OptionKindRecord {
    fn from(event: OptionKind) -> Self {
        let (kind, value) = match event {
            OptionKind::None => (0, Payload { inactive: [0; 8] }),
            OptionKind::Some { value } => (1, Payload { some: Some { value } }),
        };
        Self { kind, padding: [0; 3], value }
    }
}
