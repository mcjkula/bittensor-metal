//! The C storage interface of `Commitments::TimelockRevealCursor`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::storage::commitments::timelock_reveal_cursor::{
    self, CommitmentsTimelockRevealCursor,
};

use crate::{decode, status, storage};

/// Writes the storage key of `Commitments::TimelockRevealCursor` and reports its length.
///
/// # Safety
///
/// When `output.len` is nonzero and its pointer is non-null, the referenced bytes are writable.
/// A non-null `output_written` is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_commitments_timelock_reveal_cursor_encode(
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees both destinations for this call.
    status::from_result(unsafe {
        storage::write_key(
            timelock_reveal_cursor::encode_into,
            timelock_reveal_cursor::KEY.len(),
            output,
            output_written,
        )
    })
}
/// Decodes the stored value of `Commitments::TimelockRevealCursor`.
///
/// # Safety
///
/// When `encoded.len` is nonzero and its pointer is non-null, the referenced bytes are readable
/// and remain unwritten throughout the call. A non-null `output_value` is valid for a write of
/// one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_commitments_timelock_reveal_cursor_decode(
    encoded: Slice,
    output_value: Option<NonNull<CommitmentsTimelockRevealCursor>>,
) -> Status {
    // SAFETY: the caller guarantees the encoded bytes and each destination.
    status::from_result(unsafe {
        decode::read_layout(encoded, output_value, timelock_reveal_cursor::decode)
    })
}
