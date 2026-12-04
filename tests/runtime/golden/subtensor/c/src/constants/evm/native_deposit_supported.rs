//! The C export of the constant `EVM::NativeDepositSupported`.

use core::ptr::NonNull;

use c::slice;
use c::status::Status;
use runtime_interface::constants::evm::native_deposit_supported;

use crate::status;

/// Writes the constant `EVM::NativeDepositSupported` to `output_value`.
///
/// # Safety
///
/// `output_value`, when not null, is valid for a write of one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_constant_evm_native_deposit_supported_decode(
    output_value: Option<NonNull<u8>>,
) -> Status {
    // SAFETY: the caller guarantees the output pointer.
    status::from_result(unsafe { write_value(output_value) })
}

/// Admits `output_value` and writes the decoded constant.
///
/// # Safety
///
/// `output_value`, when not null, is valid for a write of one value.
unsafe fn write_value(output_value: Option<NonNull<u8>>) -> Result<(), Status> {
    let output_value = slice::unaligned(output_value).map_err(Status::pointer)?;
    // SAFETY: the pointer is admitted, and the caller guarantees the write.
    unsafe { output_value.write_unaligned(native_deposit_supported::VALUE) };
    Ok(())
}
