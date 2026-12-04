//! The C storage interface of `Grandpa::State`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::storage::grandpa::state;

use crate::results::pallet_grandpa_stored::Stored;
use crate::{decode, status, storage};

/// Decodes the SCALE result of `Grandpa::State`.
///
/// # Safety
///
/// The non-null, nonempty input must be readable and stable. The non-null destination must be
/// writable for one result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_grandpa_state_decode(
    encoded: Slice,
    output_value: Option<NonNull<Stored>>,
) -> Status {
    // SAFETY: the caller lends the input and writable destination.
    status::from_result(unsafe { decode_output(encoded, output_value) })
}

/// Admits the destination and decodes the record.
///
/// # Safety
///
/// The caller lends the input and writable destination.
unsafe fn decode_output(
    encoded: Slice,
    output_value: Option<NonNull<Stored>>,
) -> Result<(), Status> {
    // SAFETY: the caller lends the input and writable destination.
    unsafe {
        decode::read_layout(encoded, output_value, |input| state::decode(input).map(Stored::from))
    }
}
/// Writes the storage key of `Grandpa::State` and reports its length.
///
/// # Safety
///
/// When `output.len` is nonzero and its pointer is non-null, the referenced bytes are writable.
/// A non-null `output_written` is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_grandpa_state_encode(
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees both destinations for this call.
    status::from_result(unsafe {
        storage::write_key(state::encode_into, state::KEY.len(), output, output_written)
    })
}
