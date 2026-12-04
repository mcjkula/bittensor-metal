//! The type `evm_core.error.ExitReason`.

use runtime_interface::registry::evm_core::error::exit_reason::ExitReason;
use runtime_interface::registry::evm_core::error::exit_revert::ExitRevert;
use runtime_interface::registry::evm_core::error::exit_succeed::ExitSucceed;

use crate::registry::evm_core::error::exit_error::ExitErrorRecord;
use crate::registry::evm_core::error::exit_fatal::ExitFatalRecord;

/// The fixed C fields of the `Succeed` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Succeed {
    /// The `value` field of this event.
    pub value: ExitSucceed,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 15 } else { 31 }],
}

const _: () = assert!(
    size_of::<Succeed>() == if size_of::<usize>() == 4 { 16 } else { 32 }
        && align_of::<Succeed>() == 1,
    "the initialized payload"
);

/// The fixed C fields of the `Error` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct ErrorPayload {
    /// The `value` field of this event.
    pub value: ExitErrorRecord,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 4 } else { 8 }],
}

const _: () = assert!(
    size_of::<ErrorPayload>() == if size_of::<usize>() == 4 { 16 } else { 32 }
        && align_of::<ErrorPayload>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

/// The fixed C fields of the `Revert` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Revert {
    /// The `value` field of this event.
    pub value: ExitRevert,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 15 } else { 31 }],
}

const _: () = assert!(
    size_of::<Revert>() == if size_of::<usize>() == 4 { 16 } else { 32 }
        && align_of::<Revert>() == 1,
    "the initialized payload"
);

/// The fixed C fields of the `Fatal` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Fatal {
    /// The `value` field of this event.
    pub value: ExitFatalRecord,
}

const _: () = assert!(
    size_of::<Fatal>() == if size_of::<usize>() == 4 { 16 } else { 32 }
        && align_of::<Fatal>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `Succeed` payload.
    pub succeed: Succeed,
    /// The `Error` payload.
    pub error: ErrorPayload,
    /// The `Revert` payload.
    pub revert: Revert,
    /// The `Fatal` payload.
    pub fatal: Fatal,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; if size_of::<usize>() == 4 { 16 } else { 32 }],
}

const _: () = assert!(
    size_of::<Payload>() == if size_of::<usize>() == 4 { 16 } else { 32 }
        && align_of::<Payload>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the shared storage of the alternatives"
);

/// The C representation of the tagged value.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct ExitReasonRecord {
    /// The SCALE variant index.
    pub kind: u8,
    /// The initialized bytes before the payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 3 } else { 7 }],
    /// The selected variant payload.
    pub value: Payload,
}

const _: () = assert!(
    size_of::<ExitReasonRecord>() == if size_of::<usize>() == 4 { 20 } else { 40 }
        && align_of::<ExitReasonRecord>() == if size_of::<usize>() == 4 { 4 } else { 8 }
        && core::mem::offset_of!(ExitReasonRecord, value)
            == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the tag and aligned payload"
);

impl From<ExitReason<'_>> for ExitReasonRecord {
    fn from(event: ExitReason<'_>) -> Self {
        let (kind, value) = match event {
            ExitReason::Succeed { value } => (
                0,
                Payload {
                    succeed: Succeed {
                        value,
                        padding: [0; if size_of::<usize>() == 4 { 15 } else { 31 }],
                    },
                },
            ),
            ExitReason::Error { value } => (
                1,
                Payload {
                    error: ErrorPayload {
                        value: ExitErrorRecord::from(value),
                        padding: [0; if size_of::<usize>() == 4 { 4 } else { 8 }],
                    },
                },
            ),
            ExitReason::Revert { value } => (
                2,
                Payload {
                    revert: Revert {
                        value,
                        padding: [0; if size_of::<usize>() == 4 { 15 } else { 31 }],
                    },
                },
            ),
            ExitReason::Fatal { value } => {
                (3, Payload { fatal: Fatal { value: ExitFatalRecord::from(value) } })
            }
        };
        Self { kind, padding: [0; if size_of::<usize>() == 4 { 3 } else { 7 }], value }
    }
}
