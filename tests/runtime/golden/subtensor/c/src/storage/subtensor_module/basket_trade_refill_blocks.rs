//! The C storage interface of `SubtensorModule::BasketTradeRefillBlocks`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::storage::subtensor_module::basket_trade_refill_blocks;

use crate::{decode, status, storage};

/// Writes the storage key of `SubtensorModule::BasketTradeRefillBlocks` and reports its length.
///
/// # Safety
///
/// When `output.len` is nonzero and its pointer is non-null, the referenced bytes are writable.
/// A non-null `output_written` is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_basket_trade_refill_blocks_encode(
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees both destinations for this call.
    status::from_result(unsafe {
        storage::write_key(
            basket_trade_refill_blocks::encode_into,
            basket_trade_refill_blocks::KEY.len(),
            output,
            output_written,
        )
    })
}
/// Decodes the stored value of `SubtensorModule::BasketTradeRefillBlocks`.
///
/// # Safety
///
/// When `encoded.len` is nonzero and its pointer is non-null, the referenced bytes are readable
/// and remain unwritten throughout the call. A non-null `output_value` is valid for a write of
/// one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_basket_trade_refill_blocks_decode(
    encoded: Slice,
    output_value: Option<NonNull<u64>>,
) -> Status {
    // SAFETY: the caller guarantees the encoded bytes and each destination.
    status::from_result(unsafe {
        decode::read_scalar(encoded, output_value, basket_trade_refill_blocks::decode)
    })
}
