//! The C storage interface of `SubtensorModule::UnlockRate`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::storage::subtensor_module::unlock_rate;

use crate::{decode, status, storage};

/// Writes the storage key of `SubtensorModule::UnlockRate` and reports its length.
///
/// # Safety
///
/// When `output.len` is nonzero and its pointer is non-null, the referenced bytes are writable.
/// A non-null `output_written` is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_unlock_rate_encode(
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees both destinations for this call.
    status::from_result(unsafe {
        storage::write_key(unlock_rate::encode_into, unlock_rate::KEY.len(), output, output_written)
    })
}
/// Decodes the stored value of `SubtensorModule::UnlockRate`.
///
/// # Safety
///
/// When `encoded.len` is nonzero and its pointer is non-null, the referenced bytes are readable
/// and remain unwritten throughout the call. A non-null `output_value` is valid for a write of
/// one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_unlock_rate_decode(
    encoded: Slice,
    output_value: Option<NonNull<u64>>,
) -> Status {
    // SAFETY: the caller guarantees the encoded bytes and each destination.
    status::from_result(unsafe { decode::read_scalar(encoded, output_value, unlock_rate::decode) })
}
