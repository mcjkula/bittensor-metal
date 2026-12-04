//! The type `ethereum.transaction.eip2930.AccessListItem`.

use runtime_interface::registry::ethereum::transaction::eip2930::access_list_item::AccessListItem;
use runtime_interface::registry::primitive_types::h160;

use crate::sequence::Cursor;

/// The fixed C fields of the `AccessListItemRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct AccessListItemRecord {
    /// The `address` field of this event.
    pub address: h160::H160,
    /// The initialized bytes before `storage_keys`.
    pub padding_storage_keys: [u8; if size_of::<usize>() == 4 { 0 } else { 4 }],
    /// The `storage_keys` field of this event.
    pub storage_keys: Cursor<52>,
}

const _: () = assert!(
    size_of::<AccessListItemRecord>() == if size_of::<usize>() == 4 { 40 } else { 64 }
        && align_of::<AccessListItemRecord>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

impl From<AccessListItem<'_>> for AccessListItemRecord {
    fn from(decoded: AccessListItem<'_>) -> Self {
        let AccessListItem { address, storage_keys } = decoded;
        Self {
            address,
            padding_storage_keys: [0; if size_of::<usize>() == 4 { 0 } else { 4 }],
            storage_keys: Cursor::<52>::start_counted(&storage_keys.remaining()),
        }
    }
}
