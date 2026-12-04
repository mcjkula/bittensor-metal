//! The C storage interface of `SubtensorModule::CurrentDissolveCleanupStatus`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::storage::subtensor_module::current_dissolve_cleanup_status;

use crate::registry::pallet_subtensor::subnets::dissolution::dissolve_cleanup_status::DissolveCleanupStatusRecord;
use crate::{decode, status, storage};

/// Decodes the SCALE result of `SubtensorModule::CurrentDissolveCleanupStatus`.
///
/// # Safety
///
/// The non-null, nonempty input is readable and stable. The non-null destination is writable
/// for one result. The input remains readable and unwritten through every use of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_current_dissolve_cleanup_status_decode(
    encoded: Slice,
    output_value: Option<NonNull<DissolveCleanupStatusRecord>>,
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
    output_value: Option<NonNull<DissolveCleanupStatusRecord>>,
) -> Result<(), Status> {
    // SAFETY: the caller lends the bytes and the writable result.
    unsafe {
        decode::read_layout(encoded, output_value, |input| {
            current_dissolve_cleanup_status::decode(input).map(DissolveCleanupStatusRecord::from)
        })
    }
}
/// Writes the storage key of `SubtensorModule::CurrentDissolveCleanupStatus` and reports its
/// length.
///
/// # Safety
///
/// When `output.len` is nonzero and its pointer is non-null, the referenced bytes are writable.
/// A non-null `output_written` is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_current_dissolve_cleanup_status_encode(
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees both destinations for this call.
    status::from_result(unsafe {
        storage::write_key(
            current_dissolve_cleanup_status::encode_into,
            current_dissolve_cleanup_status::KEY.len(),
            output,
            output_written,
        )
    })
}
