//! The C storage interface of `SubtensorModule::ColdkeySwapReannouncementDelay`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::storage::subtensor_module::coldkey_swap_reannouncement_delay;

use crate::{decode, status, storage};

/// Writes the storage key of `SubtensorModule::ColdkeySwapReannouncementDelay` and reports its
/// length.
///
/// # Safety
///
/// When `output.len` is nonzero and its pointer is non-null, the referenced bytes are writable.
/// A non-null `output_written` is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_coldkey_swap_reannouncement_delay_encode(
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees both destinations for this call.
    status::from_result(unsafe {
        storage::write_key(
            coldkey_swap_reannouncement_delay::encode_into,
            coldkey_swap_reannouncement_delay::KEY.len(),
            output,
            output_written,
        )
    })
}
/// Decodes the stored value of `SubtensorModule::ColdkeySwapReannouncementDelay`.
///
/// # Safety
///
/// When `encoded.len` is nonzero and its pointer is non-null, the referenced bytes are readable
/// and remain unwritten throughout the call. A non-null `output_value` is valid for a write of
/// one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_coldkey_swap_reannouncement_delay_decode(
    encoded: Slice,
    output_value: Option<NonNull<u32>>,
) -> Status {
    // SAFETY: the caller guarantees the encoded bytes and each destination.
    status::from_result(unsafe {
        decode::read_scalar(encoded, output_value, coldkey_swap_reannouncement_delay::decode)
    })
}
