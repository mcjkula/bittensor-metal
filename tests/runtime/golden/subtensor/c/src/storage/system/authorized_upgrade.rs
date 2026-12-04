//! The C storage interface of `System::AuthorizedUpgrade`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::registry::frame_system::code_upgrade_authorization::CodeUpgradeAuthorization;
use runtime_interface::storage::system::authorized_upgrade;

use crate::{decode, status, storage};

/// Writes the storage key of `System::AuthorizedUpgrade` and reports its length.
///
/// # Safety
///
/// When `output.len` is nonzero and its pointer is non-null, the referenced bytes are writable.
/// A non-null `output_written` is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_system_authorized_upgrade_encode(
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees both destinations for this call.
    status::from_result(unsafe {
        storage::write_key(
            authorized_upgrade::encode_into,
            authorized_upgrade::KEY.len(),
            output,
            output_written,
        )
    })
}
/// Decodes the stored value of `System::AuthorizedUpgrade`.
///
/// # Safety
///
/// When `encoded.len` is nonzero and its pointer is non-null, the referenced bytes are readable
/// and remain unwritten throughout the call. A non-null `output_value` is valid for a write of
/// one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_system_authorized_upgrade_decode(
    encoded: Slice,
    output_value: Option<NonNull<CodeUpgradeAuthorization>>,
) -> Status {
    // SAFETY: the caller guarantees the encoded bytes and each destination.
    status::from_result(unsafe {
        decode::read_layout(encoded, output_value, authorized_upgrade::decode)
    })
}
