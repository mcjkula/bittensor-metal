//! The runtime API method `SubnetInfoRuntimeApi::get_subnet_to_prune`.

use core::ptr::NonNull;

use c::range::{self, Extent, Separated};
use c::slice::{self, MutSlice, Slice};
use c::status::Status;
use runtime_interface::runtime_apis::subnet_info_runtime_api::get_subnet_to_prune;

use crate::registry::subtensor_runtime_common::net_uid::OptionalNetUid;
use crate::{decode, status};

/// Decodes the result of `SubnetInfoRuntimeApi::get_subnet_to_prune`.
///
/// # Safety
///
/// When `encoded.len` is nonzero and its pointer is non-null, the referenced bytes are readable
/// and remain unwritten throughout the call. A non-null `output_value` is valid for a write of
/// one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_subnet_info_runtime_api_get_subnet_to_prune_decode(
    encoded: Slice,
    output_value: Option<NonNull<OptionalNetUid>>,
) -> Status {
    // SAFETY: the caller guarantees the encoded bytes and each destination.
    status::from_result(unsafe { decode_output(encoded, output_value) })
}

/// Admits the destination and decodes the value.
///
/// # Safety
///
/// The caller guarantees the encoded bytes and destination.
unsafe fn decode_output(
    encoded: Slice,
    output_value: Option<NonNull<OptionalNetUid>>,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees the encoded bytes and destination.
    unsafe {
        decode::read_layout(encoded, output_value, |input| {
            get_subnet_to_prune::decode(input).map(OptionalNetUid::from)
        })
    }
}
/// Encodes the inputs of `SubnetInfoRuntimeApi::get_subnet_to_prune`. Reports the required
/// length on success or insufficient capacity.
///
/// # Safety
///
/// `output`, when admitted, is valid for writes of its length. `output_written`, when admitted,
/// is valid for a write of one `usize`. Nothing else accesses the outputs or writes the inputs
/// during the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_subnet_info_runtime_api_get_subnet_to_prune_encode(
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
    let required = get_subnet_to_prune::ENCODED_BYTES;
    let result: Result<(), Status> = Ok(());
    // SAFETY: the slot is admitted and the caller guarantees the write.
    unsafe { output_written.write_unaligned(required) };
    result
}
