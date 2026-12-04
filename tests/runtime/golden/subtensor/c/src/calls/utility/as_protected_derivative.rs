//! The C export of the call `Utility::as_protected_derivative`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;

use crate::extrinsic::call::call_11_8;
use crate::status;

/// Writes the encoded call `Utility::as_protected_derivative` to `output`, and the length of
/// the encoding to `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of its C argument struct, and each object it
/// points to is valid for reads; `output` is valid for writes of its length; `output_written`,
/// when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_utility_as_protected_derivative_encode(
    arguments: Option<NonNull<u8>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { call_11_8::ENCODER.encode(arguments, output, output_written) })
}
