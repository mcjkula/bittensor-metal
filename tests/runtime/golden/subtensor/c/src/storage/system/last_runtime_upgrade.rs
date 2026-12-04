//! The C storage interface of `System::LastRuntimeUpgrade`.

use core::ptr::NonNull;

use c::range::{self, Extent, Separated};
use c::slice::{self, MutSlice, Slice};
use c::status::Status;
use runtime_interface::storage::system::last_runtime_upgrade;

use crate::results::frame_system_last_runtime_upgrade_view::View;
use crate::{results, status, storage};

/// Decodes `System::LastRuntimeUpgrade`.
///
/// # Safety
/// - A non-null destination is aligned and writable for one view.
/// - The input stays readable and unwritten for all uses of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_system_last_runtime_upgrade_decode(
    encoded: Slice,
    output: Option<NonNull<View>>,
) -> Status {
    // SAFETY: the caller guarantees the pointers under the export contract.
    status::from_result(unsafe { decode_output(encoded, output) })
}

/// Admits the destination and decodes the view.
///
/// # Safety
///
/// The caller guarantees the pointers under the export contract.
unsafe fn decode_output(encoded: Slice, output: Option<NonNull<View>>) -> Result<(), Status> {
    // SAFETY: the caller lends initialized bytes for all uses of the view.
    let input = unsafe { encoded.bytes() }.map_err(Status::extent)?;
    let Ok(output) = slice::aligned(output) else { return Err(Status::InvalidArgument) };
    let _: Separated = range::admit([Extent::pointee(Some(output))], [encoded.extent()])
        .map_err(Status::ranges)?;
    let value = last_runtime_upgrade::decode(input).map_err(results::status)?;
    let view = View::from(&value);
    // SAFETY: the admitted destination is writable and disjoint from the input.
    unsafe { output.write(view) };
    Ok(())
}
/// Writes the storage key of `System::LastRuntimeUpgrade` and reports its length.
///
/// # Safety
///
/// When `output.len` is nonzero and its pointer is non-null, the referenced bytes are writable.
/// A non-null `output_written` is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_system_last_runtime_upgrade_encode(
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees both destinations for this call.
    status::from_result(unsafe {
        storage::write_key(
            last_runtime_upgrade::encode_into,
            last_runtime_upgrade::KEY.len(),
            output,
            output_written,
        )
    })
}
