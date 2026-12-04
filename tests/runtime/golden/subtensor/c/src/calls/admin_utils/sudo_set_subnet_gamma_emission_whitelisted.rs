//! The C export of the call `AdminUtils::sudo_set_subnet_gamma_emission_whitelisted`.

use core::ptr::NonNull;

use c::range::{Extent, SingleCheck};
use c::slice;
use c::status::Status;
use runtime_interface::calls::admin_utils::sudo_set_subnet_gamma_emission_whitelisted::Arguments;
use runtime_interface::check::CheckedEncodeError;
use scale::output::EncodeError;

use crate::status;

/// Writes the encoded call `AdminUtils::sudo_set_subnet_gamma_emission_whitelisted` to
/// `output`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`]; `output`, when not
/// null, is valid for a write of [`Arguments::ENCODED_BYTES`] bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_admin_utils_sudo_set_subnet_gamma_emission_whitelisted_encode(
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
    let mut staged = [0; Arguments::ENCODED_BYTES];
    match arguments.encode_into(&mut staged) {
        Ok(_) => {
            // SAFETY: the pointer is admitted and separated from every input, the caller guarantees
            //  the write, and a byte array needs no alignment.
            unsafe { output.write_unaligned(staged) };
            Ok(())
        }
        Err(CheckedEncodeError::Bool | CheckedEncodeError::Char) => {
            Err(Status::RuntimeEncodeMismatch)
        }
        Err(CheckedEncodeError::Output(EncodeError::OutputTooSmall)) => Err(Status::OutputTooSmall),
    }
}
