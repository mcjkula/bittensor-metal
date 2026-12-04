//! The type `Result`.

use c::slice::Slice;
use runtime_interface::registry::variants::genesis_builder_build_state::ResultKind;

/// The fixed C fields of the `Err` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Err {
    /// The `value` field of this event.
    pub value: Slice,
}

const _: () = assert!(
    size_of::<Err>() == if size_of::<usize>() == 4 { 8 } else { 16 }
        && align_of::<Err>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `Err` payload.
    pub error: Err,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; if size_of::<usize>() == 4 { 8 } else { 16 }],
}

const _: () = assert!(
    size_of::<Payload>() == if size_of::<usize>() == 4 { 8 } else { 16 }
        && align_of::<Payload>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the shared storage of the alternatives"
);

/// The C representation of the tagged value.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct ResultKindRecord {
    /// The SCALE variant index.
    pub kind: u8,
    /// The initialized bytes before the payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 3 } else { 7 }],
    /// The selected variant payload.
    pub value: Payload,
}

const _: () = assert!(
    size_of::<ResultKindRecord>() == if size_of::<usize>() == 4 { 12 } else { 24 }
        && align_of::<ResultKindRecord>() == if size_of::<usize>() == 4 { 4 } else { 8 }
        && core::mem::offset_of!(ResultKindRecord, value)
            == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the tag and aligned payload"
);

impl From<ResultKind<'_>> for ResultKindRecord {
    fn from(event: ResultKind<'_>) -> Self {
        let (kind, value) = match event {
            ResultKind::Ok => {
                (0, Payload { inactive: [0; if size_of::<usize>() == 4 { 8 } else { 16 }] })
            }
            ResultKind::Err { value } => (
                1,
                Payload { error: Err { value: Slice { ptr: value.as_ptr(), len: value.len() } } },
            ),
        };
        Self { kind, padding: [0; if size_of::<usize>() == 4 { 3 } else { 7 }], value }
    }
}
