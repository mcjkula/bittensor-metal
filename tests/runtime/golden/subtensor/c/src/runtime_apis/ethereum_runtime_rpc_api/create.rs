//! The runtime API method `EthereumRuntimeRPCApi::create`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::runtime_apis::ethereum_runtime_rpc_api::create;

use crate::extrinsic::call::input_1085;
use crate::registry::variants::ethereum_runtime_rpc_api_create::ResultKindRecord;
use crate::{decode, status};

/// Writes the encoded inputs of `EthereumRuntimeRPCApi::create` to `output`, and the length of
/// the encoding to `output_written`.
///
/// # Safety
///
/// `inputs`, when not null, is valid for a read of its C input struct, and each object it
/// points to is valid for reads; `output` is valid for writes of its length; `output_written`,
/// when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_ethereum_runtime_rpc_api_create_encode(
    inputs: Option<NonNull<u8>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input_1085::ENCODER.encode(inputs, output, output_written) })
}
/// Decodes the SCALE result of `EthereumRuntimeRPCApi::create`.
///
/// # Safety
///
/// The non-null, nonempty input is readable and stable. The non-null destination is writable
/// for one result. The input remains readable and unwritten through every use of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_ethereum_runtime_rpc_api_create_decode(
    encoded: Slice,
    output_value: Option<NonNull<ResultKindRecord>>,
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
    output_value: Option<NonNull<ResultKindRecord>>,
) -> Result<(), Status> {
    // SAFETY: the caller lends the bytes and the writable result.
    unsafe {
        decode::read_layout(encoded, output_value, |input| {
            create::decode(input).map(ResultKindRecord::from)
        })
    }
}
