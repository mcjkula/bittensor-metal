//! The C storage interface of `SubtensorModule::MinDelegateTake`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::registry::sp_arithmetic::per_things::per_u16::PerU16;
use runtime_interface::storage::subtensor_module::min_delegate_take;

use crate::{decode, status, storage};

/// Writes the storage key of `SubtensorModule::MinDelegateTake` and reports its length.
///
/// # Safety
///
/// When `output.len` is nonzero and its pointer is non-null, the referenced bytes are writable.
/// A non-null `output_written` is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_min_delegate_take_encode(
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees both destinations for this call.
    status::from_result(unsafe {
        storage::write_key(
            min_delegate_take::encode_into,
            min_delegate_take::KEY.len(),
            output,
            output_written,
        )
    })
}
/// Decodes the stored value of `SubtensorModule::MinDelegateTake`.
///
/// # Safety
///
/// When `encoded.len` is nonzero and its pointer is non-null, the referenced bytes are readable
/// and remain unwritten throughout the call. A non-null `output_value` is valid for a write of
/// one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_min_delegate_take_decode(
    encoded: Slice,
    output_value: Option<NonNull<PerU16>>,
) -> Status {
    // SAFETY: the caller guarantees the encoded bytes and each destination.
    status::from_result(unsafe {
        decode::read_layout(encoded, output_value, min_delegate_take::decode)
    })
}
