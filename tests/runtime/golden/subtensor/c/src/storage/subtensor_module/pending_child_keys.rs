//! The C storage interface of `SubtensorModule::PendingChildKeys`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::storage::subtensor_module::pending_child_keys::{
    self, Key, PendingChildKeys,
};

use crate::sequence::Cursor;
use crate::{decode, status, storage};

/// The fixed C fields of the `PendingChildKeysRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct PendingChildKeysRecord {
    /// The `field_0` field of this event.
    pub field_0: Cursor<50>,
    /// The initialized bytes before `field_1`.
    pub padding_field_1: [u8; if size_of::<usize>() == 4 { 4 } else { 0 }],
    /// The `field_1` field of this event.
    pub field_1: u64,
}

const _: () = assert!(
    size_of::<PendingChildKeysRecord>() == if size_of::<usize>() == 4 { 32 } else { 48 }
        && align_of::<PendingChildKeysRecord>() == 8,
    "the initialized payload"
);

impl From<PendingChildKeys<'_>> for PendingChildKeysRecord {
    fn from(decoded: PendingChildKeys<'_>) -> Self {
        let PendingChildKeys { field_0, field_1 } = decoded;
        Self {
            field_0: Cursor::<50>::start_counted(&field_0.remaining()),
            padding_field_1: [0; if size_of::<usize>() == 4 { 4 } else { 0 }],
            field_1,
        }
    }
}
/// Decodes the SCALE result of `SubtensorModule::PendingChildKeys`.
///
/// # Safety
///
/// The non-null, nonempty input is readable and stable. The non-null destination is writable
/// for one result. The input remains readable and unwritten through every use of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_pending_child_keys_decode(
    encoded: Slice,
    output_value: Option<NonNull<PendingChildKeysRecord>>,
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
    output_value: Option<NonNull<PendingChildKeysRecord>>,
) -> Result<(), Status> {
    // SAFETY: the caller lends the bytes and the writable result.
    unsafe {
        decode::read_layout(encoded, output_value, |input| {
            pending_child_keys::decode(input).map(PendingChildKeysRecord::from)
        })
    }
}
/// Writes the storage key of `SubtensorModule::PendingChildKeys` and reports its length.
///
/// # Safety
///
/// A non-null `key` has readable storage for one `Key`. When `output.len` is nonzero and its
/// pointer is non-null, the bytes are writable. A non-null `output_written` is valid for one
/// `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_pending_child_keys_encode(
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
            pending_child_keys::encode_into,
            pending_child_keys::KEY_BYTES,
            output,
            output_written,
        )
    }
}
