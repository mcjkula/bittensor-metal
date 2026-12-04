//! The C storage interface of `Sudo::Key`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::storage::sudo::key;

use crate::{decode, status, storage};

/// Writes the storage key of `Sudo::Key` and reports its length.
///
/// # Safety
///
/// When `output.len` is nonzero and its pointer is non-null, the referenced bytes are writable.
/// A non-null `output_written` is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_sudo_key_encode(
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees both destinations for this call.
    status::from_result(unsafe {
        storage::write_key(key::encode_into, key::KEY.len(), output, output_written)
    })
}
/// Decodes the stored value of `Sudo::Key`.
///
/// # Safety
///
/// When `encoded.len` is nonzero and its pointer is non-null, the referenced bytes are readable
/// and remain unwritten throughout the call. A non-null `output_value` is valid for a write of
/// one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_sudo_key_decode(
    encoded: Slice,
    output_value: Option<NonNull<AccountId32>>,
) -> Status {
    // SAFETY: the caller guarantees the encoded bytes and each destination.
    status::from_result(unsafe { decode::read_layout(encoded, output_value, key::decode) })
}
