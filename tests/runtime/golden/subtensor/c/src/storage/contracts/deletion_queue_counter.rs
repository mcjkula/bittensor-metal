//! The C storage interface of `Contracts::DeletionQueueCounter`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::registry::pallet_contracts::storage::deletion_queue::DeletionQueue;
use runtime_interface::storage::contracts::deletion_queue_counter;

use crate::{decode, status, storage};

/// Writes the storage key of `Contracts::DeletionQueueCounter` and reports its length.
///
/// # Safety
///
/// When `output.len` is nonzero and its pointer is non-null, the referenced bytes are writable.
/// A non-null `output_written` is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_contracts_deletion_queue_counter_encode(
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees both destinations for this call.
    status::from_result(unsafe {
        storage::write_key(
            deletion_queue_counter::encode_into,
            deletion_queue_counter::KEY.len(),
            output,
            output_written,
        )
    })
}
/// Decodes the stored value of `Contracts::DeletionQueueCounter`.
///
/// # Safety
///
/// When `encoded.len` is nonzero and its pointer is non-null, the referenced bytes are readable
/// and remain unwritten throughout the call. A non-null `output_value` is valid for a write of
/// one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_contracts_deletion_queue_counter_decode(
    encoded: Slice,
    output_value: Option<NonNull<DeletionQueue>>,
) -> Status {
    // SAFETY: the caller guarantees the encoded bytes and each destination.
    status::from_result(unsafe {
        decode::read_layout(encoded, output_value, deletion_queue_counter::decode)
    })
}
