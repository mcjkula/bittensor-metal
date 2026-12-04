//! The type `subtensor_runtime_common.proxy.ProxyFilterInfo`.

use runtime_interface::registry::subtensor_runtime_common::proxy::proxy_filter::ProxyFilter;

use crate::registry::subtensor_runtime_common::proxy::filter_mode::FilterModeRecord;
use crate::sequence::Cursor;

/// The fixed C fields of the `ProxyFilterRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct ProxyFilterRecord {
    /// The `proxy_type` field of this event.
    pub proxy_type: u8,
    /// The initialized bytes before `name`.
    pub padding_name: [u8; if size_of::<usize>() == 4 { 3 } else { 7 }],
    /// The `name` field of this event.
    pub name: Cursor<16>,
    /// The `deprecated` field of this event.
    pub deprecated: u8,
    /// The initialized bytes before `filter_mode`.
    pub padding_filter_mode: [u8; if size_of::<usize>() == 4 { 3 } else { 7 }],
    /// The `filter_mode` field of this event.
    pub filter_mode: FilterModeRecord,
}

const _: () = assert!(
    size_of::<ProxyFilterRecord>() == if size_of::<usize>() == 4 { 52 } else { 104 }
        && align_of::<ProxyFilterRecord>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

impl From<ProxyFilter<'_>> for ProxyFilterRecord {
    fn from(decoded: ProxyFilter<'_>) -> Self {
        let ProxyFilter { proxy_type, name, deprecated, filter_mode } = decoded;
        Self {
            proxy_type,
            padding_name: [0; if size_of::<usize>() == 4 { 3 } else { 7 }],
            name: Cursor::<16>::start_counted(&name.remaining()),
            deprecated,
            padding_filter_mode: [0; if size_of::<usize>() == 4 { 3 } else { 7 }],
            filter_mode: FilterModeRecord::from(filter_mode),
        }
    }
}
