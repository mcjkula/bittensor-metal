//! The type `subtensor_runtime_common.proxy.CallInfo`.

use runtime_interface::registry::subtensor_runtime_common::proxy::call::Call;

use crate::registry::variants::subtensor_runtime_common_proxy_call_constraint_kind::OptionKindRecord;
use crate::sequence::Cursor;

/// The fixed C fields of the `CallRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct CallRecord {
    /// The `pallet_name` field of this event.
    pub pallet_name: Cursor<16>,
    /// The `pallet_index` field of this event.
    pub pallet_index: u8,
    /// The initialized bytes before `call_name`.
    pub padding_call_name: [u8; if size_of::<usize>() == 4 { 3 } else { 7 }],
    /// The `call_name` field of this event.
    pub call_name: Cursor<16>,
    /// The `call_index` field of this event.
    pub call_index: u8,
    /// The initialized bytes before `constraint`.
    pub padding_constraint: [u8; if size_of::<usize>() == 4 { 3 } else { 7 }],
    /// The `constraint` field of this event.
    pub constraint: OptionKindRecord,
}

const _: () = assert!(
    size_of::<CallRecord>() == if size_of::<usize>() == 4 { 116 } else { 232 }
        && align_of::<CallRecord>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

impl From<Call<'_>> for CallRecord {
    fn from(decoded: Call<'_>) -> Self {
        let Call { pallet_name, pallet_index, call_name, call_index, constraint } = decoded;
        Self {
            pallet_name: Cursor::<16>::start_counted(&pallet_name.remaining()),
            pallet_index,
            padding_call_name: [0; if size_of::<usize>() == 4 { 3 } else { 7 }],
            call_name: Cursor::<16>::start_counted(&call_name.remaining()),
            call_index,
            padding_constraint: [0; if size_of::<usize>() == 4 { 3 } else { 7 }],
            constraint: OptionKindRecord::from(constraint),
        }
    }
}
