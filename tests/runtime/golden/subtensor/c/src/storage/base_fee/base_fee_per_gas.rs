//! The C storage interface of `BaseFee::BaseFeePerGas`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::registry::primitive_types::u256;
use runtime_interface::storage::base_fee::base_fee_per_gas;

use crate::{decode, status, storage};

/// Writes the storage key of `BaseFee::BaseFeePerGas` and reports its length.
///
/// # Safety
///
/// When `output.len` is nonzero and its pointer is non-null, the referenced bytes are writable.
/// A non-null `output_written` is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_base_fee_base_fee_per_gas_encode(
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees both destinations for this call.
    status::from_result(unsafe {
        storage::write_key(
            base_fee_per_gas::encode_into,
            base_fee_per_gas::KEY.len(),
            output,
            output_written,
        )
    })
}
/// Decodes the stored value of `BaseFee::BaseFeePerGas`.
///
/// # Safety
///
/// When `encoded.len` is nonzero and its pointer is non-null, the referenced bytes are readable
/// and remain unwritten throughout the call. A non-null `output_value` is valid for a write of
/// one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_base_fee_base_fee_per_gas_decode(
    encoded: Slice,
    output_value: Option<NonNull<u256::U256>>,
) -> Status {
    // SAFETY: the caller guarantees the encoded bytes and each destination.
    status::from_result(unsafe {
        decode::read_layout(encoded, output_value, base_fee_per_gas::decode)
    })
}
