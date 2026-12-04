//! The C storage interface of `SubtensorModule::TaoUsdPriceOracle`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::storage::subtensor_module::tao_usd_price_oracle;

use crate::{decode, status, storage};

/// Writes the storage key of `SubtensorModule::TaoUsdPriceOracle` and reports its length.
///
/// # Safety
///
/// When `output.len` is nonzero and its pointer is non-null, the referenced bytes are writable.
/// A non-null `output_written` is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_tao_usd_price_oracle_encode(
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees both destinations for this call.
    status::from_result(unsafe {
        storage::write_key(
            tao_usd_price_oracle::encode_into,
            tao_usd_price_oracle::KEY.len(),
            output,
            output_written,
        )
    })
}
/// Decodes the stored value of `SubtensorModule::TaoUsdPriceOracle`.
///
/// # Safety
///
/// When `encoded.len` is nonzero and its pointer is non-null, the referenced bytes are readable
/// and remain unwritten throughout the call. A non-null `output_value` is valid for a write of
/// one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_tao_usd_price_oracle_decode(
    encoded: Slice,
    output_value: Option<NonNull<AccountId32>>,
) -> Status {
    // SAFETY: the caller guarantees the encoded bytes and each destination.
    status::from_result(unsafe {
        decode::read_layout(encoded, output_value, tao_usd_price_oracle::decode)
    })
}
