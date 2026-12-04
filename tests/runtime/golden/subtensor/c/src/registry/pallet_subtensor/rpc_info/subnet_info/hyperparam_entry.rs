//! The type `pallet_subtensor.rpc_info.subnet_info.HyperparamEntry`.

use runtime_interface::registry::pallet_subtensor::rpc_info::subnet_info::hyperparam_entry::HyperparamEntry;

use crate::registry::pallet_subtensor::rpc_info::subnet_info::hyperparam::HyperparamRecord;
use crate::sequence::Cursor;

/// The fixed C fields of the `HyperparamEntryRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct HyperparamEntryRecord {
    /// The `name` field of this event.
    pub name: Cursor<16>,
    /// The initialized bytes before `value`.
    pub padding_value: [u8; if size_of::<usize>() == 4 { 4 } else { 0 }],
    /// The `value` field of this event.
    pub value: HyperparamRecord,
}

const _: () = assert!(
    size_of::<HyperparamEntryRecord>() == if size_of::<usize>() == 4 { 48 } else { 64 }
        && align_of::<HyperparamEntryRecord>() == 8,
    "the initialized payload"
);

impl From<HyperparamEntry<'_>> for HyperparamEntryRecord {
    fn from(decoded: HyperparamEntry<'_>) -> Self {
        let HyperparamEntry { name, value } = decoded;
        Self {
            name: Cursor::<16>::start_counted(&name.remaining()),
            padding_value: [0; if size_of::<usize>() == 4 { 4 } else { 0 }],
            value: HyperparamRecord::from(value),
        }
    }
}
