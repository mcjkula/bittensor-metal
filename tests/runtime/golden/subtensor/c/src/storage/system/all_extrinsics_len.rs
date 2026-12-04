//! The C storage interface of `System::AllExtrinsicsLen`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::storage::system::all_extrinsics_len;

use crate::{decode, status, storage};

/// Writes the storage key of `System::AllExtrinsicsLen` and reports its length.
///
/// # Safety
///
/// When `output.len` is nonzero and its pointer is non-null, the referenced bytes are writable.
/// A non-null `output_written` is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_system_all_extrinsics_len_encode(
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees both destinations for this call.
    status::from_result(unsafe {
        storage::write_key(
            all_extrinsics_len::encode_into,
            all_extrinsics_len::KEY.len(),
            output,
            output_written,
        )
    })
}
/// Decodes the stored value of `System::AllExtrinsicsLen`.
///
/// # Safety
///
/// When `encoded.len` is nonzero and its pointer is non-null, the referenced bytes are readable
/// and remain unwritten throughout the call. A non-null `output_value` is valid for a write of
/// one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_system_all_extrinsics_len_decode(
    encoded: Slice,
    output_value: Option<NonNull<u32>>,
) -> Status {
    // SAFETY: the caller guarantees the encoded bytes and each destination.
    status::from_result(unsafe {
        decode::read_scalar(encoded, output_value, all_extrinsics_len::decode)
    })
}
