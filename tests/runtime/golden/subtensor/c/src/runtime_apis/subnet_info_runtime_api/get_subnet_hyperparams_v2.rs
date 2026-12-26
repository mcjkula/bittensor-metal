//! The runtime API method `SubnetInfoRuntimeApi::get_subnet_hyperparams_v2`.

use core::ptr::NonNull;

use c::range::{self, Extent};
use c::slice::{self, MutSlice, Slice};
use c::status::Status;
use runtime_interface::runtime_apis::subnet_info_runtime_api::get_subnet_hyperparams_v2::{
    self, Input,
};
use scale::output::EncodeError;

use crate::results::subnet_info_runtime_api_get_subnet_hyperparams_v2::OptionalSubnetHyperparamsV2;
use crate::{decode, status};

/// Decodes the SCALE result of `SubnetInfoRuntimeApi::get_subnet_hyperparams_v2`.
///
/// # Safety
///
/// The non-null, nonempty input must be readable and stable. The non-null destination must be
/// writable for one result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_subnet_info_runtime_api_get_subnet_hyperparams_v2_decode(
    encoded: Slice,
    output_value: Option<NonNull<OptionalSubnetHyperparamsV2>>,
) -> Status {
    // SAFETY: the caller lends the input and writable destination.
    status::from_result(unsafe { decode_output(encoded, output_value) })
}

/// Admits the destination and decodes the record.
///
/// # Safety
///
/// The caller lends the input and writable destination.
unsafe fn decode_output(
    encoded: Slice,
    output_value: Option<NonNull<OptionalSubnetHyperparamsV2>>,
) -> Result<(), Status> {
    // SAFETY: the caller lends the input and writable destination.
    unsafe {
        decode::read_layout(encoded, output_value, |input| {
            get_subnet_hyperparams_v2::decode(input).map(OptionalSubnetHyperparamsV2::from)
        })
    }
}
/// Encodes the inputs of `SubnetInfoRuntimeApi::get_subnet_hyperparams_v2`. Reports the
/// required length on success or insufficient capacity.
///
/// # Safety
///
/// `inputs`, when admitted, is valid for a read of one [`Input`]. `output`, when admitted, is
/// valid for writes of its length. `output_written`, when admitted, is valid for a write of one
/// `usize`. Nothing else accesses the outputs or writes the inputs during the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_subnet_info_runtime_api_get_subnet_hyperparams_v2_encode(
    inputs: Option<NonNull<Input>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees all pointers under the function contract.
    status::from_result(unsafe { encode_inputs(inputs, output, output_written) })
}

/// Admits the pointers and encodes the inputs.
///
/// # Safety
///
/// The caller guarantees all pointers under the export contract.
unsafe fn encode_inputs(
    inputs: Option<NonNull<Input>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let Ok(inputs) = slice::aligned(inputs) else { return Err(Status::InvalidArgument) };
    let output_written = slice::unaligned(output_written).map_err(Status::pointer)?;
    let separated = range::admit(
        [output.extent(), Extent::pointee(Some(output_written))],
        [Extent::pointee(Some(inputs))],
    )
    .map_err(Status::ranges)?;
    // SAFETY: the pointer is admitted, and the caller guarantees the read.
    let inputs = unsafe { inputs.read() };
    let required = Input::ENCODED_BYTES;
    let result = if output.len < required {
        Err(Status::OutputTooSmall)
    } else {
        // SAFETY: the output is separated from every input and the caller guarantees the write.
        let target =
            unsafe { output.zeroed_prefix(required, separated) }.map_err(Status::extent)?;
        match inputs.encode_into(target) {
            Ok(_) => Ok(()),
            Err(EncodeError::OutputTooSmall) => Err(Status::OutputTooSmall),
        }
    };
    // SAFETY: the slot is admitted and the caller guarantees the write.
    unsafe { output_written.write_unaligned(required) };
    result
}
