//! The C storage interface of `MevShield::NextPendingExtrinsicIndex`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::storage::mev_shield::next_pending_extrinsic_index;

use crate::{decode, status, storage};

/// Writes the storage key of `MevShield::NextPendingExtrinsicIndex` and reports its length.
///
/// # Safety
///
/// When `output.len` is nonzero and its pointer is non-null, the referenced bytes are writable.
/// A non-null `output_written` is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_mev_shield_next_pending_extrinsic_index_encode(
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees both destinations for this call.
    status::from_result(unsafe {
        storage::write_key(
            next_pending_extrinsic_index::encode_into,
            next_pending_extrinsic_index::KEY.len(),
            output,
            output_written,
        )
    })
}
/// Decodes the stored value of `MevShield::NextPendingExtrinsicIndex`.
///
/// # Safety
///
/// When `encoded.len` is nonzero and its pointer is non-null, the referenced bytes are readable
/// and remain unwritten throughout the call. A non-null `output_value` is valid for a write of
/// one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_mev_shield_next_pending_extrinsic_index_decode(
    encoded: Slice,
    output_value: Option<NonNull<u32>>,
) -> Status {
    // SAFETY: the caller guarantees the encoded bytes and each destination.
    status::from_result(unsafe {
        decode::read_scalar(encoded, output_value, next_pending_extrinsic_index::decode)
    })
}
