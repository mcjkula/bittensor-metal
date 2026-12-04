//! The type `pallet_contracts.primitives.ExecReturnValue`.

use runtime_interface::registry::pallet_contracts::primitives::exec_return::ExecReturn;
use runtime_interface::registry::pallet_contracts_uapi::flags::return_flags::ReturnFlags;

use crate::sequence::Cursor;

/// The fixed C fields of the `ExecReturnRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct ExecReturnRecord {
    /// The `flags` field of this event.
    pub flags: ReturnFlags,
    /// The initialized bytes before `data`.
    pub padding_data: [u8; if size_of::<usize>() == 4 { 0 } else { 4 }],
    /// The `data` field of this event.
    pub data: Cursor<16>,
}

const _: () = assert!(
    size_of::<ExecReturnRecord>() == if size_of::<usize>() == 4 { 24 } else { 48 }
        && align_of::<ExecReturnRecord>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

impl From<ExecReturn<'_>> for ExecReturnRecord {
    fn from(decoded: ExecReturn<'_>) -> Self {
        let ExecReturn { flags, data } = decoded;
        Self {
            flags,
            padding_data: [0; if size_of::<usize>() == 4 { 0 } else { 4 }],
            data: Cursor::<16>::start_counted(&data.remaining()),
        }
    }
}
