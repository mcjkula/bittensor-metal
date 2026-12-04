//! The type `DelegateInfoRuntimeApi.get_delegated`.

use runtime_interface::registry::tuples::delegate_info_runtime_api_get_delegated_item::DelegateInfoRuntimeApiGetDelegatedItem;

use crate::registry::pallet_subtensor::rpc_info::delegate_info::delegate::DelegateRecord;
use crate::registry::tuples::delegate_info_runtime_api_get_delegated_item_field1::DelegateInfoRuntimeApiGetDelegatedItemField1Record;

/// The fixed C fields of the `DelegateInfoRuntimeApiGetDelegatedItemRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct DelegateInfoRuntimeApiGetDelegatedItemRecord {
    /// The `field_0` field of this event.
    pub field_0: DelegateRecord,
    /// The `field_1` field of this event.
    pub field_1: DelegateInfoRuntimeApiGetDelegatedItemField1Record,
}

const _: () = assert!(
    size_of::<DelegateInfoRuntimeApiGetDelegatedItemRecord>()
        == if size_of::<usize>() == 4 { 160 } else { 224 }
        && align_of::<DelegateInfoRuntimeApiGetDelegatedItemRecord>() == 8,
    "the initialized payload"
);

impl From<DelegateInfoRuntimeApiGetDelegatedItem<'_>>
    for DelegateInfoRuntimeApiGetDelegatedItemRecord
{
    fn from(decoded: DelegateInfoRuntimeApiGetDelegatedItem<'_>) -> Self {
        let DelegateInfoRuntimeApiGetDelegatedItem { field_0, field_1 } = decoded;
        Self {
            field_0: DelegateRecord::from(field_0),
            field_1: DelegateInfoRuntimeApiGetDelegatedItemField1Record::from(field_1),
        }
    }
}
