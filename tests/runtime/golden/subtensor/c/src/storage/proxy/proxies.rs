//! The C storage interface of `Proxy::Proxies`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use runtime_interface::storage::proxy::proxies::{self, Key, Proxies};

use crate::sequence::Cursor;
use crate::{decode, status, storage};

/// The fixed C fields of the `ProxiesRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct ProxiesRecord {
    /// The `field_0` field of this event.
    pub field_0: Cursor<550>,
    /// The initialized bytes before `field_1`.
    pub padding_field_1: [u8; if size_of::<usize>() == 4 { 4 } else { 0 }],
    /// The `field_1` field of this event.
    pub field_1: TaoBalance,
}

const _: () = assert!(
    size_of::<ProxiesRecord>() == if size_of::<usize>() == 4 { 32 } else { 48 }
        && align_of::<ProxiesRecord>() == 8,
    "the initialized payload"
);

impl From<Proxies<'_>> for ProxiesRecord {
    fn from(decoded: Proxies<'_>) -> Self {
        let Proxies { field_0, field_1 } = decoded;
        Self {
            field_0: Cursor::<550>::start_counted(&field_0.remaining()),
            padding_field_1: [0; if size_of::<usize>() == 4 { 4 } else { 0 }],
            field_1,
        }
    }
}
/// Decodes the SCALE result of `Proxy::Proxies`.
///
/// # Safety
///
/// The non-null, nonempty input is readable and stable. The non-null destination is writable
/// for one result. The input remains readable and unwritten through every use of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_proxy_proxies_decode(
    encoded: Slice,
    output_value: Option<NonNull<ProxiesRecord>>,
) -> Status {
    // SAFETY: the caller lends the bytes and the writable result.
    status::from_result(unsafe { decode_output(encoded, output_value) })
}

/// Admits the destination and decodes the result.
///
/// # Safety
///
/// The caller lends the bytes and writable result.
unsafe fn decode_output(
    encoded: Slice,
    output_value: Option<NonNull<ProxiesRecord>>,
) -> Result<(), Status> {
    // SAFETY: the caller lends the bytes and the writable result.
    unsafe {
        decode::read_layout(encoded, output_value, |input| {
            proxies::decode(input).map(ProxiesRecord::from)
        })
    }
}
/// Writes the storage key of `Proxy::Proxies` and reports its length.
///
/// # Safety
///
/// A non-null `key` has readable storage for one `Key`. When `output.len` is nonzero and its
/// pointer is non-null, the bytes are writable. A non-null `output_written` is valid for one
/// `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_proxy_proxies_encode(
    key: Option<NonNull<Key>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller lends the key and the two destinations.
    status::from_result(unsafe { encode_key(key, output, output_written) })
}

/// Admits the key and outputs, then writes the encoded storage key.
///
/// # Safety
///
/// The caller lends the key and both destinations.
unsafe fn encode_key(
    key: Option<NonNull<Key>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    // SAFETY: the caller lends the key and the two destinations.
    unsafe {
        storage::write_map_key(
            key,
            proxies::encode_into,
            proxies::KEY_BYTES,
            output,
            output_written,
        )
    }
}
