//! The C storage interface of `Grandpa::PendingChange`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::storage::grandpa::pending_change;

use crate::registry::pallet_grandpa::stored_pending_change::StoredPendingChangeRecord;
use crate::{decode, status, storage};

/// Decodes the SCALE result of `Grandpa::PendingChange`.
///
/// # Safety
///
/// The non-null, nonempty input is readable and stable. The non-null destination is writable
/// for one result. The input remains readable and unwritten through every use of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_grandpa_pending_change_decode(
    encoded: Slice,
    output_value: Option<NonNull<StoredPendingChangeRecord>>,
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
    output_value: Option<NonNull<StoredPendingChangeRecord>>,
) -> Result<(), Status> {
    // SAFETY: the caller lends the bytes and the writable result.
    unsafe {
        decode::read_layout(encoded, output_value, |input| {
            pending_change::decode(input).map(StoredPendingChangeRecord::from)
        })
    }
}
/// Writes the storage key of `Grandpa::PendingChange` and reports its length.
///
/// # Safety
///
/// When `output.len` is nonzero and its pointer is non-null, the referenced bytes are writable.
/// A non-null `output_written` is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_grandpa_pending_change_encode(
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees both destinations for this call.
    status::from_result(unsafe {
        storage::write_key(
            pending_change::encode_into,
            pending_change::KEY.len(),
            output,
            output_written,
        )
    })
}
