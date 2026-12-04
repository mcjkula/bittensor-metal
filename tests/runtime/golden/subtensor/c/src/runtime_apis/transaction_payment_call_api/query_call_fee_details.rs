//! The runtime API method `TransactionPaymentCallApi::query_call_fee_details`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::runtime_apis::transaction_payment_call_api::query_call_fee_details;

use crate::extrinsic::call::input_1075;
use crate::results::pallet_transaction_payment_types_fee_details::FeeDetails;
use crate::{decode, status};

/// Writes the encoded inputs of `TransactionPaymentCallApi::query_call_fee_details` to
/// `output`, and the length of the encoding to `output_written`.
///
/// # Safety
///
/// `inputs`, when not null, is valid for a read of its C input struct, and each object it
/// points to is valid for reads; `output` is valid for writes of its length; `output_written`,
/// when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_transaction_payment_call_api_query_call_fee_details_encode(
    inputs: Option<NonNull<u8>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input_1075::ENCODER.encode(inputs, output, output_written) })
}
/// Decodes the SCALE result of `TransactionPaymentCallApi::query_call_fee_details`.
///
/// # Safety
///
/// The non-null, nonempty input must be readable and stable. The non-null destination must be
/// writable for one result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_transaction_payment_call_api_query_call_fee_details_decode(
    encoded: Slice,
    output_value: Option<NonNull<FeeDetails>>,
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
    output_value: Option<NonNull<FeeDetails>>,
) -> Result<(), Status> {
    // SAFETY: the caller lends the input and writable destination.
    unsafe {
        decode::read_layout(encoded, output_value, |input| {
            query_call_fee_details::decode(input).map(FeeDetails::from)
        })
    }
}
