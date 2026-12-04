//! The runtime API method `Core::version`.

use core::ptr::NonNull;

use c::range::{self, Extent, Separated};
use c::slice::{self, MutSlice, Slice};
use c::status::Status;
use runtime_interface::runtime_apis::core_api::version;

use crate::results::sp_version_runtime_version_view::View;
use crate::{results, status};

/// Decodes `Core::version`.
///
/// # Safety
/// - A non-null destination is aligned and writable for one view.
/// - The input stays readable and unwritten for all uses of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_core_version_decode(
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
    let value = version::decode(input).map_err(results::status)?;
    let view = View::from(&value);
    // SAFETY: the admitted destination is writable and disjoint from the input.
    unsafe { output.write(view) };
    Ok(())
}
/// Encodes the inputs of `Core::version`. Reports the required length on success or
/// insufficient capacity.
///
/// # Safety
///
/// `output`, when admitted, is valid for writes of its length. `output_written`, when admitted,
/// is valid for a write of one `usize`. Nothing else accesses the outputs or writes the inputs
/// during the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_core_version_encode(
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees all pointers under the function contract.
    status::from_result(unsafe { encode_inputs(output, output_written) })
}

/// Admits the pointers and encodes the inputs.
///
/// # Safety
///
/// The caller guarantees all pointers under the export contract.
unsafe fn encode_inputs(
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let output_written = slice::unaligned(output_written).map_err(Status::pointer)?;
    let _: Separated = range::admit([output.extent(), Extent::pointee(Some(output_written))], [])
        .map_err(Status::ranges)?;
    let required = version::ENCODED_BYTES;
    let result: Result<(), Status> = Ok(());
    // SAFETY: the slot is admitted and the caller guarantees the write.
    unsafe { output_written.write_unaligned(required) };
    result
}
