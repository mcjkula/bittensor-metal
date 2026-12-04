//! The type `evm_core.error.ExitFatal`.

use c::slice::Slice;
use runtime_interface::registry::evm_core::error::exit_fatal::ExitFatal;

use crate::registry::evm_core::error::exit_error::ExitErrorRecord;

/// The fixed C fields of the `CallErrorAsFatal` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct CallErrorAsFatal {
    /// The `value` field of this event.
    pub value: ExitErrorRecord,
}

const _: () = assert!(
    size_of::<CallErrorAsFatal>() == if size_of::<usize>() == 4 { 12 } else { 24 }
        && align_of::<CallErrorAsFatal>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

/// The fixed C fields of the `Other` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Message {
    /// The `value` field of this event.
    pub value: Slice,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 4 } else { 8 }],
}

const _: () = assert!(
    size_of::<Message>() == if size_of::<usize>() == 4 { 12 } else { 24 }
        && align_of::<Message>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `CallErrorAsFatal` payload.
    pub call_error_as_fatal: CallErrorAsFatal,
    /// The `Other` payload.
    pub other: Message,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; if size_of::<usize>() == 4 { 12 } else { 24 }],
}

const _: () = assert!(
    size_of::<Payload>() == if size_of::<usize>() == 4 { 12 } else { 24 }
        && align_of::<Payload>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the shared storage of the alternatives"
);

/// The C representation of the tagged value.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct ExitFatalRecord {
    /// The SCALE variant index.
    pub kind: u8,
    /// The initialized bytes before the payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 3 } else { 7 }],
    /// The selected variant payload.
    pub value: Payload,
}

const _: () = assert!(
    size_of::<ExitFatalRecord>() == if size_of::<usize>() == 4 { 16 } else { 32 }
        && align_of::<ExitFatalRecord>() == if size_of::<usize>() == 4 { 4 } else { 8 }
        && core::mem::offset_of!(ExitFatalRecord, value)
            == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the tag and aligned payload"
);

impl From<ExitFatal<'_>> for ExitFatalRecord {
    fn from(event: ExitFatal<'_>) -> Self {
        let (kind, value) = match event {
            ExitFatal::NotSupported => {
                (0, Payload { inactive: [0; if size_of::<usize>() == 4 { 12 } else { 24 }] })
            }
            ExitFatal::UnhandledInterrupt => {
                (1, Payload { inactive: [0; if size_of::<usize>() == 4 { 12 } else { 24 }] })
            }
            ExitFatal::CallErrorAsFatal { value } => (
                2,
                Payload {
                    call_error_as_fatal: CallErrorAsFatal { value: ExitErrorRecord::from(value) },
                },
            ),
            ExitFatal::Message { value } => (
                3,
                Payload {
                    other: Message {
                        value: Slice { ptr: value.as_ptr(), len: value.len() },
                        padding: [0; if size_of::<usize>() == 4 { 4 } else { 8 }],
                    },
                },
            ),
        };
        Self { kind, padding: [0; if size_of::<usize>() == 4 { 3 } else { 7 }], value }
    }
}
