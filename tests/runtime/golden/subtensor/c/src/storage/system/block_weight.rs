//! The C storage interface of `System::BlockWeight`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::storage::system::block_weight;

use crate::results::system_block_weight::SystemBlockWeight;
use crate::{decode, status, storage};

/// Writes the decoded value of `System::BlockWeight`.
///
/// # Safety
///
/// The input is readable for its length. The non-null destination is writable for one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_system_block_weight_decode(
    encoded: Slice,
    output_value: Option<NonNull<SystemBlockWeight>>,
) -> Status {
    // SAFETY: the caller guarantees the pointers under the export contract.
    status::from_result(unsafe { decode_output(encoded, output_value) })
}

/// Admits the destination and decodes the record.
///
/// # Safety
///
/// The caller lends the input and writable destination.
unsafe fn decode_output(
    encoded: Slice,
    output_value: Option<NonNull<SystemBlockWeight>>,
) -> Result<(), Status> {
    // SAFETY: the caller lends the input and the writable destination.
    unsafe {
        decode::read_layout(encoded, output_value, |input| {
            block_weight::decode(input).map(SystemBlockWeight::from)
        })
    }
}
/// Writes the storage key of `System::BlockWeight` and reports its length.
///
/// # Safety
///
/// When `output.len` is nonzero and its pointer is non-null, the referenced bytes are writable.
/// A non-null `output_written` is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_system_block_weight_encode(
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees both destinations for this call.
    status::from_result(unsafe {
        storage::write_key(
            block_weight::encode_into,
            block_weight::KEY.len(),
            output,
            output_written,
        )
    })
}
