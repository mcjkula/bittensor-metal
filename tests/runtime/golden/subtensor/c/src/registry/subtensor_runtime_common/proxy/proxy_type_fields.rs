//! The type `subtensor_runtime_common.proxy.ProxyTypeInfo`.

use runtime_interface::registry::subtensor_runtime_common::proxy::proxy_type_fields::ProxyTypeFields;

use crate::sequence::Cursor;

/// The fixed C fields of the `ProxyTypeFieldsRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct ProxyTypeFieldsRecord {
    /// The `name` field of this event.
    pub name: Cursor<16>,
    /// The `index` field of this event.
    pub index: u8,
    /// The `deprecated` field of this event.
    pub deprecated: u8,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 2 } else { 6 }],
}

const _: () = assert!(
    size_of::<ProxyTypeFieldsRecord>() == if size_of::<usize>() == 4 { 24 } else { 48 }
        && align_of::<ProxyTypeFieldsRecord>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

impl From<ProxyTypeFields<'_>> for ProxyTypeFieldsRecord {
    fn from(decoded: ProxyTypeFields<'_>) -> Self {
        let ProxyTypeFields { name, index, deprecated } = decoded;
        Self {
            name: Cursor::<16>::start_counted(&name.remaining()),
            index,
            deprecated,
            padding: [0; if size_of::<usize>() == 4 { 2 } else { 6 }],
        }
    }
}
