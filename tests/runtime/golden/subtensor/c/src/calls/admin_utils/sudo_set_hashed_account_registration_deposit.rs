//! The C export of the call `AdminUtils::sudo_set_hashed_account_registration_deposit`.

use core::ptr::NonNull;

use c::range::{Extent, SingleCheck};
use c::slice;
use c::status::Status;
use runtime_interface::calls::admin_utils::sudo_set_hashed_account_registration_deposit::Arguments;
use scale::output::EncodeError;

use crate::status;

/// Writes the encoded call `AdminUtils::sudo_set_hashed_account_registration_deposit` to
/// `output`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`]; `output`, when not
/// null, is valid for a write of [`Arguments::ENCODED_BYTES`] bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_admin_utils_sudo_set_hashed_account_registration_deposit_encode(
    arguments: Option<NonNull<Arguments>>,
    output: Option<NonNull<[u8; Arguments::ENCODED_BYTES]>>,
) -> Status {
    // SAFETY: the caller guarantees the pointers under the function contract.
    status::from_result(unsafe { encode_call(arguments, output) })
}

/// Admits the pointers and writes the encoded call.
///
/// # Safety
///
/// The caller guarantees the pointers under the export contract.
unsafe fn encode_call(
    arguments: Option<NonNull<Arguments>>,
    output: Option<NonNull<[u8; Arguments::ENCODED_BYTES]>>,
) -> Result<(), Status> {
    let Ok(arguments) = slice::aligned(arguments) else { return Err(Status::InvalidArgument) };
    let output = slice::unaligned(output).map_err(Status::pointer)?;
    let _ = SingleCheck::new(Extent::pointee(Some(output)))
        .and_then(|check| check.without(Extent::pointee(Some(arguments))))
        .map_err(Status::ranges)?;
    // SAFETY: the pointer is admitted, and the caller guarantees the read.
    let arguments = unsafe { arguments.as_ref() };
    // SAFETY: the pointer is admitted and separated from every input, the caller guarantees
    //  the write, and zeroing initializes caller storage before forming `&mut`.
    unsafe { output.as_ptr().write_bytes(0, 1) };
    // SAFETY: the byte array is now initialized and exclusively lent for the call.
    let target = unsafe { &mut *output.as_ptr() };
    match arguments.encode_into(target) {
        Ok(_) => Ok(()),
        Err(EncodeError::OutputTooSmall) => Err(Status::OutputTooSmall),
    }
}
