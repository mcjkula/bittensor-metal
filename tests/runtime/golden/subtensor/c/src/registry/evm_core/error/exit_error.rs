//! The type `evm_core.error.ExitError`.

use c::slice::Slice;
use runtime_interface::registry::evm_core::error::exit_error::ExitError;
use runtime_interface::registry::evm_core::opcode::Opcode;

/// The fixed C fields of the `InvalidCode` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct InvalidCode {
    /// The `value` field of this event.
    pub value: Opcode,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 7 } else { 15 }],
}

const _: () = assert!(
    size_of::<InvalidCode>() == if size_of::<usize>() == 4 { 8 } else { 16 }
        && align_of::<InvalidCode>() == 1,
    "the initialized payload"
);

/// The fixed C fields of the `Other` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Message {
    /// The `value` field of this event.
    pub value: Slice,
}

const _: () = assert!(
    size_of::<Message>() == if size_of::<usize>() == 4 { 8 } else { 16 }
        && align_of::<Message>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `InvalidCode` payload.
    pub invalid_code: InvalidCode,
    /// The `Other` payload.
    pub other: Message,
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
pub struct ExitErrorRecord {
    /// The SCALE variant index.
    pub kind: u8,
    /// The initialized bytes before the payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 3 } else { 7 }],
    /// The selected variant payload.
    pub value: Payload,
}

const _: () = assert!(
    size_of::<ExitErrorRecord>() == if size_of::<usize>() == 4 { 12 } else { 24 }
        && align_of::<ExitErrorRecord>() == if size_of::<usize>() == 4 { 4 } else { 8 }
        && core::mem::offset_of!(ExitErrorRecord, value)
            == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the tag and aligned payload"
);

impl From<ExitError<'_>> for ExitErrorRecord {
    fn from(event: ExitError<'_>) -> Self {
        let (kind, value) = match event {
            ExitError::StackUnderflow => {
                (0, Payload { inactive: [0; if size_of::<usize>() == 4 { 8 } else { 16 }] })
            }
            ExitError::StackOverflow => {
                (1, Payload { inactive: [0; if size_of::<usize>() == 4 { 8 } else { 16 }] })
            }
            ExitError::InvalidJump => {
                (2, Payload { inactive: [0; if size_of::<usize>() == 4 { 8 } else { 16 }] })
            }
            ExitError::InvalidRange => {
                (3, Payload { inactive: [0; if size_of::<usize>() == 4 { 8 } else { 16 }] })
            }
            ExitError::DesignatedInvalid => {
                (4, Payload { inactive: [0; if size_of::<usize>() == 4 { 8 } else { 16 }] })
            }
            ExitError::CallTooDeep => {
                (5, Payload { inactive: [0; if size_of::<usize>() == 4 { 8 } else { 16 }] })
            }
            ExitError::CreateCollision => {
                (6, Payload { inactive: [0; if size_of::<usize>() == 4 { 8 } else { 16 }] })
            }
            ExitError::CreateContractLimit => {
                (7, Payload { inactive: [0; if size_of::<usize>() == 4 { 8 } else { 16 }] })
            }
            ExitError::InvalidCode { value } => (
                15,
                Payload {
                    invalid_code: InvalidCode {
                        value,
                        padding: [0; if size_of::<usize>() == 4 { 7 } else { 15 }],
                    },
                },
            ),
            ExitError::OutOfOffset => {
                (8, Payload { inactive: [0; if size_of::<usize>() == 4 { 8 } else { 16 }] })
            }
            ExitError::OutOfGas => {
                (9, Payload { inactive: [0; if size_of::<usize>() == 4 { 8 } else { 16 }] })
            }
            ExitError::OutOfFund => {
                (10, Payload { inactive: [0; if size_of::<usize>() == 4 { 8 } else { 16 }] })
            }
            ExitError::PcUnderflow => {
                (11, Payload { inactive: [0; if size_of::<usize>() == 4 { 8 } else { 16 }] })
            }
            ExitError::CreateEmpty => {
                (12, Payload { inactive: [0; if size_of::<usize>() == 4 { 8 } else { 16 }] })
            }
            ExitError::Message { value } => (
                13,
                Payload {
                    other: Message { value: Slice { ptr: value.as_ptr(), len: value.len() } },
                },
            ),
            ExitError::MaxNonce => {
                (14, Payload { inactive: [0; if size_of::<usize>() == 4 { 8 } else { 16 }] })
            }
        };
        Self { kind, padding: [0; if size_of::<usize>() == 4 { 3 } else { 7 }], value }
    }
}
