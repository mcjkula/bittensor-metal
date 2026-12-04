//! The C storage interface of `AdminUtils::HashedAccountsEnabled`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::storage::admin_utils::hashed_accounts_enabled;

use crate::{decode, status, storage};

/// Writes the storage key of `AdminUtils::HashedAccountsEnabled` and reports its length.
///
/// # Safety
///
/// When `output.len` is nonzero and its pointer is non-null, the referenced bytes are writable.
/// A non-null `output_written` is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_admin_utils_hashed_accounts_enabled_encode(
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees both destinations for this call.
    status::from_result(unsafe {
        storage::write_key(
            hashed_accounts_enabled::encode_into,
            hashed_accounts_enabled::KEY.len(),
            output,
            output_written,
        )
    })
}
/// Decodes the stored value of `AdminUtils::HashedAccountsEnabled`.
///
/// # Safety
///
/// When `encoded.len` is nonzero and its pointer is non-null, the referenced bytes are readable
/// and remain unwritten throughout the call. A non-null `output_value` is valid for a write of
/// one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_admin_utils_hashed_accounts_enabled_decode(
    encoded: Slice,
    output_value: Option<NonNull<u8>>,
) -> Status {
    // SAFETY: the caller guarantees the encoded bytes and each destination.
    status::from_result(unsafe {
        decode::read_scalar(encoded, output_value, hashed_accounts_enabled::decode)
    })
}
