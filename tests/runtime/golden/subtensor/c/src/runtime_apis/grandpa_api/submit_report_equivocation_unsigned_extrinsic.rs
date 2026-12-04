//! The runtime API method `GrandpaApi::submit_report_equivocation_unsigned_extrinsic`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::runtime_apis::grandpa_api::submit_report_equivocation_unsigned_extrinsic;

use crate::extrinsic::call::input_1066;
use crate::{decode, status};

/// Writes the encoded inputs of `GrandpaApi::submit_report_equivocation_unsigned_extrinsic` to
/// `output`, and the length of the encoding to `output_written`.
///
/// # Safety
///
/// `inputs`, when not null, is valid for a read of its C input struct, and each object it
/// points to is valid for reads; `output` is valid for writes of its length; `output_written`,
/// when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_grandpa_api_submit_report_equivocation_unsigned_extrinsic_encode(
    inputs: Option<NonNull<u8>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input_1066::ENCODER.encode(inputs, output, output_written) })
}
/// Decodes the result of `GrandpaApi::submit_report_equivocation_unsigned_extrinsic`.
///
/// # Safety
///
/// When `encoded.len` is nonzero and its pointer is non-null, the referenced bytes are readable
/// and remain unwritten throughout the call. A non-null `output_value` is valid for a write of
/// one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_grandpa_api_submit_report_equivocation_unsigned_extrinsic_decode(
    encoded: Slice,
    output_value: Option<NonNull<u8>>,
) -> Status {
    // SAFETY: the caller guarantees the encoded bytes and each destination.
    status::from_result(unsafe { decode_output(encoded, output_value) })
}

/// Admits the destination and decodes the value.
///
/// # Safety
///
/// The caller guarantees the encoded bytes and destination.
unsafe fn decode_output(encoded: Slice, output_value: Option<NonNull<u8>>) -> Result<(), Status> {
    // SAFETY: the caller guarantees the encoded bytes and destination.
    unsafe {
        decode::read_layout(encoded, output_value, |input| {
            submit_report_equivocation_unsigned_extrinsic::decode(input)
                .map(|value| u8::from(value.is_some()))
        })
    }
}
