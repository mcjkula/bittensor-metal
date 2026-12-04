//! The C storage interface of `SubtensorModule::MechWeightDelegatePurgeQueue`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::storage::subtensor_module::mech_weight_delegate_purge_queue::{self, Key};

use crate::registry::variants::subtensor_module_mech_weight_delegate_purge_queue::OptionKindRecord;
use crate::{decode, status, storage};

/// Decodes the SCALE result of `SubtensorModule::MechWeightDelegatePurgeQueue`.
///
/// # Safety
///
/// The non-null, nonempty input is readable and stable. The non-null destination is writable
/// for one result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_mech_weight_delegate_purge_queue_decode(
    encoded: Slice,
    output_value: Option<NonNull<OptionKindRecord>>,
) -> Status {
    // SAFETY: the caller lends the bytes and the writable result.
    status::from_result(unsafe { decode_output(encoded, output_value) })
}

/// Admits the destination and decodes the result.
///
/// # Safety
///
/// The caller lends the bytes and writable result.
unsafe fn decode_output(
    encoded: Slice,
    output_value: Option<NonNull<OptionKindRecord>>,
) -> Result<(), Status> {
    // SAFETY: the caller lends the bytes and the writable result.
    unsafe {
        decode::read_layout(encoded, output_value, |input| {
            mech_weight_delegate_purge_queue::decode(input).map(OptionKindRecord::from)
        })
    }
}
/// Writes the storage key of `SubtensorModule::MechWeightDelegatePurgeQueue` and reports its
/// length.
///
/// # Safety
///
/// A non-null `key` has readable storage for one `Key`. When `output.len` is nonzero and its
/// pointer is non-null, the bytes are writable. A non-null `output_written` is valid for one
/// `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_mech_weight_delegate_purge_queue_encode(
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
            mech_weight_delegate_purge_queue::encode_into,
            mech_weight_delegate_purge_queue::KEY_BYTES,
            output,
            output_written,
        )
    }
}
