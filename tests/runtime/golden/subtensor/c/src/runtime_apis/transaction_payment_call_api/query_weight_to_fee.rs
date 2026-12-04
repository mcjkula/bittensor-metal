//! The runtime API method `TransactionPaymentCallApi::query_weight_to_fee`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use runtime_interface::runtime_apis::transaction_payment_call_api::query_weight_to_fee;

use crate::input::{self, Mirror};
use crate::registry::sp_weights::weight_v2::weight::Weight;
use crate::{decode, status};

/// The C layout of the input of `TransactionPaymentCallApi::query_weight_to_fee`
/// (`BittensorMetalNodeSubtensorTransactionPaymentCallApiQueryWeightToFeeInput`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Input {
    /// The field `weight`, of type `sp_weights::weight_v2::Weight`.
    weight: Weight,
}

const _: () = assert!(
    size_of::<Input>() == 16,
    "`BittensorMetalNodeSubtensorTransactionPaymentCallApiQueryWeightToFeeInput` is 16 bytes"
);
const _: () = assert!(
    align_of::<Input>() == 8,
    "`BittensorMetalNodeSubtensorTransactionPaymentCallApiQueryWeightToFeeInput` is aligned to 8"
);

impl Mirror for Input {
    type Native<'call> = query_weight_to_fee::Input;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let weight = unsafe { self.weight.native(lent) }?;
        Ok(query_weight_to_fee::Input { weight })
    }
}

/// Writes the encoded inputs of `TransactionPaymentCallApi::query_weight_to_fee` to `output`,
/// and the length of the encoding to `output_written`.
///
/// # Safety
///
/// `inputs`, when not null, is valid for a read of one [`Input`], and each sequence it lends is
/// valid for reads of its items; `output` is valid for writes of its length; `output_written`,
/// when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_transaction_payment_call_api_query_weight_to_fee_encode(
    inputs: Option<NonNull<Input>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(inputs, output, output_written) })
}
/// Decodes the result of `TransactionPaymentCallApi::query_weight_to_fee`.
///
/// # Safety
///
/// When `encoded.len` is nonzero and its pointer is non-null, the referenced bytes are readable
/// and remain unwritten throughout the call. A non-null `output_value` is valid for a write of
/// one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_transaction_payment_call_api_query_weight_to_fee_decode(
    encoded: Slice,
    output_value: Option<NonNull<TaoBalance>>,
) -> Status {
    // SAFETY: the caller guarantees the encoded bytes and each destination.
    status::from_result(unsafe {
        decode::read_layout(encoded, output_value, query_weight_to_fee::decode)
    })
}
