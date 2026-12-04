//! The runtime API method `BlockBuilder::check_inherents`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::runtime_apis::block_builder_api::check_inherents;

use crate::extrinsic::call::input_1055;
use crate::registry::sp_inherents::check_inherents_result::CheckInherentsResultRecord;
use crate::{decode, status};

/// Writes the encoded inputs of `BlockBuilder::check_inherents` to `output`, and the length of
/// the encoding to `output_written`.
///
/// # Safety
///
/// `inputs`, when not null, is valid for a read of its C input struct, and each object it
/// points to is valid for reads; `output` is valid for writes of its length; `output_written`,
/// when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_block_builder_check_inherents_encode(
    inputs: Option<NonNull<u8>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input_1055::ENCODER.encode(inputs, output, output_written) })
}
/// Decodes the SCALE result of `BlockBuilder::check_inherents`.
///
/// # Safety
///
/// The non-null, nonempty input is readable and stable. The non-null destination is writable
/// for one result. The input remains readable and unwritten through every use of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_block_builder_check_inherents_decode(
    encoded: Slice,
    output_value: Option<NonNull<CheckInherentsResultRecord>>,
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
    output_value: Option<NonNull<CheckInherentsResultRecord>>,
) -> Result<(), Status> {
    // SAFETY: the caller lends the bytes and the writable result.
    unsafe {
        decode::read_layout(encoded, output_value, |input| {
            check_inherents::decode(input).map(CheckInherentsResultRecord::from)
        })
    }
}
