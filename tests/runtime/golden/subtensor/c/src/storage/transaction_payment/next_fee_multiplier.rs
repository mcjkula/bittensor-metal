//! The C storage interface of `TransactionPayment::NextFeeMultiplier`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::registry::sp_arithmetic::fixed_point::fixed_u128::FixedU128;
use runtime_interface::storage::transaction_payment::next_fee_multiplier;

use crate::{decode, status, storage};

/// Writes the storage key of `TransactionPayment::NextFeeMultiplier` and reports its length.
///
/// # Safety
///
/// When `output.len` is nonzero and its pointer is non-null, the referenced bytes are writable.
/// A non-null `output_written` is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_transaction_payment_next_fee_multiplier_encode(
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees both destinations for this call.
    status::from_result(unsafe {
        storage::write_key(
            next_fee_multiplier::encode_into,
            next_fee_multiplier::KEY.len(),
            output,
            output_written,
        )
    })
}
/// Decodes the stored value of `TransactionPayment::NextFeeMultiplier`.
///
/// # Safety
///
/// When `encoded.len` is nonzero and its pointer is non-null, the referenced bytes are readable
/// and remain unwritten throughout the call. A non-null `output_value` is valid for a write of
/// one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_transaction_payment_next_fee_multiplier_decode(
    encoded: Slice,
    output_value: Option<NonNull<FixedU128>>,
) -> Status {
    // SAFETY: the caller guarantees the encoded bytes and each destination.
    status::from_result(unsafe {
        decode::read_layout(encoded, output_value, next_fee_multiplier::decode)
    })
}
