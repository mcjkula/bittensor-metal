//! The C export of the call `SubtensorModule::dispute_coldkey_swap`.

use core::ptr::NonNull;

use c::slice;
use c::status::Status;
use runtime_interface::calls::subtensor_module::dispute_coldkey_swap;
use scale::output::EncodeError;

use crate::status;

/// Writes the encoded call `SubtensorModule::dispute_coldkey_swap` to `output`.
///
/// # Safety
///
/// `output`, when not null, is valid for a write of the encoded call's bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_subtensor_module_dispute_coldkey_swap_encode(
    output: Option<NonNull<[u8; dispute_coldkey_swap::ENCODED_BYTES]>>,
) -> Status {
    // SAFETY: the caller guarantees the pointers under the function contract.
    status::from_result(unsafe { encode_call(output) })
}

/// Admits the pointers and writes the encoded call.
///
/// # Safety
///
/// The caller guarantees the pointers under the export contract.
unsafe fn encode_call(
    output: Option<NonNull<[u8; dispute_coldkey_swap::ENCODED_BYTES]>>,
) -> Result<(), Status> {
    let output = slice::unaligned(output).map_err(Status::pointer)?;
    // SAFETY: the pointer is admitted and separated from every input, the caller guarantees
    //  the write, and zeroing initializes caller storage before forming `&mut`.
    unsafe { output.as_ptr().write_bytes(0, 1) };
    // SAFETY: the byte array is now initialized and exclusively lent for the call.
    let target = unsafe { &mut *output.as_ptr() };
    match dispute_coldkey_swap::encode_into(target) {
        Ok(_) => Ok(()),
        Err(EncodeError::OutputTooSmall) => Err(Status::OutputTooSmall),
    }
}
