//! The type `Option`.

use runtime_interface::registry::variants::contracts_api_call_events::OptionKind;

use crate::sequence::Cursor;

/// The fixed C fields of the `Some` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Some {
    /// The `value` field of this event.
    pub value: Cursor<682>,
}

const _: () = assert!(
    size_of::<Some>() == if size_of::<usize>() == 4 { 20 } else { 40 }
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
    pub inactive: [u8; if size_of::<usize>() == 4 { 20 } else { 40 }],
}

const _: () = assert!(
    size_of::<Payload>() == if size_of::<usize>() == 4 { 20 } else { 40 }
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
    size_of::<OptionKindRecord>() == if size_of::<usize>() == 4 { 24 } else { 48 }
        && align_of::<OptionKindRecord>() == if size_of::<usize>() == 4 { 4 } else { 8 }
        && core::mem::offset_of!(OptionKindRecord, value)
            == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the tag and aligned payload"
);

impl From<OptionKind<'_>> for OptionKindRecord {
    fn from(event: OptionKind<'_>) -> Self {
        let (kind, value) = match event {
            OptionKind::None => {
                (0, Payload { inactive: [0; if size_of::<usize>() == 4 { 20 } else { 40 }] })
            }
            OptionKind::Some { value } => (
                1,
                Payload {
                    some: Some {
                        value: Cursor::<682>::start_counted(&(value.length, value.encoded)),
                    },
                },
            ),
        };
        Self { kind, padding: [0; if size_of::<usize>() == 4 { 3 } else { 7 }], value }
    }
}
