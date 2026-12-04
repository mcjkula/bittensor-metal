//! The C storage interface of `SubtensorModule::BetaIndexSnapshot`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::registry::pallet_subtensor::pallet::beta_index_snapshot_of::BetaIndexSnapshotOf;
use runtime_interface::storage::subtensor_module::beta_index_snapshot;

use crate::{decode, status, storage};

/// Writes the storage key of `SubtensorModule::BetaIndexSnapshot` and reports its length.
///
/// # Safety
///
/// When `output.len` is nonzero and its pointer is non-null, the referenced bytes are writable.
/// A non-null `output_written` is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_beta_index_snapshot_encode(
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees both destinations for this call.
    status::from_result(unsafe {
        storage::write_key(
            beta_index_snapshot::encode_into,
            beta_index_snapshot::KEY.len(),
            output,
            output_written,
        )
    })
}
/// Decodes the stored value of `SubtensorModule::BetaIndexSnapshot`.
///
/// # Safety
///
/// When `encoded.len` is nonzero and its pointer is non-null, the referenced bytes are readable
/// and remain unwritten throughout the call. A non-null `output_value` is valid for a write of
/// one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_beta_index_snapshot_decode(
    encoded: Slice,
    output_value: Option<NonNull<BetaIndexSnapshotOf>>,
) -> Status {
    // SAFETY: the caller guarantees the encoded bytes and each destination.
    status::from_result(unsafe {
        decode::read_layout(encoded, output_value, beta_index_snapshot::decode)
    })
}
