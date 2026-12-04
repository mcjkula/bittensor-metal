//! The C storage interface of `Proxy::Announcements`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use runtime_interface::storage::proxy::announcements::{self, Announcements, Key};

use crate::sequence::Cursor;
use crate::{decode, status, storage};

/// The fixed C fields of the `AnnouncementsRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct AnnouncementsRecord {
    /// The `field_0` field of this event.
    pub field_0: Cursor<554>,
    /// The initialized bytes before `field_1`.
    pub padding_field_1: [u8; if size_of::<usize>() == 4 { 4 } else { 0 }],
    /// The `field_1` field of this event.
    pub field_1: TaoBalance,
}

const _: () = assert!(
    size_of::<AnnouncementsRecord>() == if size_of::<usize>() == 4 { 32 } else { 48 }
        && align_of::<AnnouncementsRecord>() == 8,
    "the initialized payload"
);

impl From<Announcements<'_>> for AnnouncementsRecord {
    fn from(decoded: Announcements<'_>) -> Self {
        let Announcements { field_0, field_1 } = decoded;
        Self {
            field_0: Cursor::<554>::start_counted(&field_0.remaining()),
            padding_field_1: [0; if size_of::<usize>() == 4 { 4 } else { 0 }],
            field_1,
        }
    }
}
/// Decodes the SCALE result of `Proxy::Announcements`.
///
/// # Safety
///
/// The non-null, nonempty input is readable and stable. The non-null destination is writable
/// for one result. The input remains readable and unwritten through every use of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_proxy_announcements_decode(
    encoded: Slice,
    output_value: Option<NonNull<AnnouncementsRecord>>,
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
    output_value: Option<NonNull<AnnouncementsRecord>>,
) -> Result<(), Status> {
    // SAFETY: the caller lends the bytes and the writable result.
    unsafe {
        decode::read_layout(encoded, output_value, |input| {
            announcements::decode(input).map(AnnouncementsRecord::from)
        })
    }
}
/// Writes the storage key of `Proxy::Announcements` and reports its length.
///
/// # Safety
///
/// A non-null `key` has readable storage for one `Key`. When `output.len` is nonzero and its
/// pointer is non-null, the bytes are writable. A non-null `output_written` is valid for one
/// `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_proxy_announcements_encode(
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
            announcements::encode_into,
            announcements::KEY_BYTES,
            output,
            output_written,
        )
    }
}
