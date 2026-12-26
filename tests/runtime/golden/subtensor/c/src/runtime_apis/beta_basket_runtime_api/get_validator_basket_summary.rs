//! The runtime API method `BetaBasketRuntimeApi::get_validator_basket_summary`.

use core::ptr::NonNull;

use c::range::{self, Extent};
use c::slice::{self, MutSlice, Slice};
use c::status::Status;
use runtime_interface::runtime_apis::beta_basket_runtime_api::get_validator_basket_summary::{
    self, Input,
};
use scale::output::EncodeError;

use crate::registry::pallet_subtensor::rpc_info::basket_info::basket_summary::BasketSummaryRecord;
use crate::{decode, status};

/// Decodes the SCALE result of `BetaBasketRuntimeApi::get_validator_basket_summary`.
///
/// # Safety
///
/// The non-null, nonempty input is readable and stable. The non-null destination is writable
/// for one result. The input remains readable and unwritten through every use of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_beta_basket_runtime_api_get_validator_basket_summary_decode(
    encoded: Slice,
    output_value: Option<NonNull<BasketSummaryRecord>>,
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
    output_value: Option<NonNull<BasketSummaryRecord>>,
) -> Result<(), Status> {
    // SAFETY: the caller lends the bytes and the writable result.
    unsafe {
        decode::read_layout(encoded, output_value, |input| {
            get_validator_basket_summary::decode(input).map(BasketSummaryRecord::from)
        })
    }
}
/// Encodes the inputs of `BetaBasketRuntimeApi::get_validator_basket_summary`. Reports the
/// required length on success or insufficient capacity.
///
/// # Safety
///
/// `inputs`, when admitted, is valid for a read of one [`Input`]. `output`, when admitted, is
/// valid for writes of its length. `output_written`, when admitted, is valid for a write of one
/// `usize`. Nothing else accesses the outputs or writes the inputs during the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_beta_basket_runtime_api_get_validator_basket_summary_encode(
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
