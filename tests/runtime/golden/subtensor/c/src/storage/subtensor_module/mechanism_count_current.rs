//! The C storage interface of `SubtensorModule::MechanismCountCurrent`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::registry::subtensor_runtime_common::mech_id::MechId;
use runtime_interface::storage::subtensor_module::mechanism_count_current::{self, Key};

use crate::{decode, status, storage};

/// Writes the storage key of `SubtensorModule::MechanismCountCurrent` and reports its length.
///
/// # Safety
///
/// A non-null `key` has readable storage for one `Key`. When `output.len` is nonzero and its
/// pointer is non-null, the bytes are writable. A non-null `output_written` is valid for one
/// `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_mechanism_count_current_encode(
    key: Option<NonNull<Key>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller lends the key and the two destinations.
    status::from_result(unsafe { encode_key(key, output, output_written) })
}

/// Admits the key and outputs, then writes the encoded storage key.
///
/// # Safety
///
/// The caller lends the key and both destinations.
unsafe fn encode_key(
    key: Option<NonNull<Key>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    // SAFETY: the caller lends the key and the two destinations.
    unsafe {
        storage::write_map_key(
            key,
            |key, target| mechanism_count_current::encode_into(*key, target),
            mechanism_count_current::KEY_BYTES,
            output,
            output_written,
        )
    }
}
/// Decodes the stored value of `SubtensorModule::MechanismCountCurrent`.
///
/// # Safety
///
/// When `encoded.len` is nonzero and its pointer is non-null, the referenced bytes are readable
/// and remain unwritten throughout the call. A non-null `output_value` is valid for a write of
/// one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_mechanism_count_current_decode(
    encoded: Slice,
    output_value: Option<NonNull<MechId>>,
) -> Status {
    // SAFETY: the caller guarantees the encoded bytes and each destination.
    status::from_result(unsafe {
        decode::read_layout(encoded, output_value, mechanism_count_current::decode)
    })
}
