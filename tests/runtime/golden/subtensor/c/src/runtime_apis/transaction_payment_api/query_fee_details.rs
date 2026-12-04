//! The runtime API method `TransactionPaymentApi::query_fee_details`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::runtime_apis::transaction_payment_api::query_fee_details;

use crate::input::{self, Mirror};
use crate::registry::fp_self_contained::unchecked_extrinsic::UncheckedExtrinsic;
use crate::results::pallet_transaction_payment_types_fee_details::FeeDetails;
use crate::{decode, status};

/// The C layout of the input of `TransactionPaymentApi::query_fee_details`
/// (`BittensorMetalNodeSubtensorTransactionPaymentApiQueryFeeDetailsInput`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Input {
    /// The field `uxt`, of type `fp_self_contained::unchecked_extrinsic::UncheckedExtrinsic`.
    uxt: UncheckedExtrinsic,
    /// The field `len`, of type `u32`.
    len: u32,
}

const _: () = assert!(
    size_of::<Input>() == if cfg!(target_pointer_width = "64") { 24 } else { 12 },
    "`BittensorMetalNodeSubtensorTransactionPaymentApiQueryFeeDetailsInput` is 24 bytes where a pointer is 8, and 12 where it is 4"
);
const _: () = assert!(
    align_of::<Input>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorTransactionPaymentApiQueryFeeDetailsInput` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for Input {
    type Native<'call> = query_fee_details::Input<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let uxt = unsafe { self.uxt.native(lent) }?;
        let len = self.len;
        Ok(query_fee_details::Input { uxt, len })
    }
}

/// Writes the encoded inputs of `TransactionPaymentApi::query_fee_details` to `output`, and the
/// length of the encoding to `output_written`.
///
/// # Safety
///
/// `inputs`, when not null, is valid for a read of one [`Input`], and each sequence it lends is
/// valid for reads of its items; `output` is valid for writes of its length; `output_written`,
/// when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_transaction_payment_api_query_fee_details_encode(
    inputs: Option<NonNull<Input>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(inputs, output, output_written) })
}
/// Decodes the SCALE result of `TransactionPaymentApi::query_fee_details`.
///
/// # Safety
///
/// The non-null, nonempty input must be readable and stable. The non-null destination must be
/// writable for one result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_transaction_payment_api_query_fee_details_decode(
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
            query_fee_details::decode(input).map(FeeDetails::from)
        })
    }
}
