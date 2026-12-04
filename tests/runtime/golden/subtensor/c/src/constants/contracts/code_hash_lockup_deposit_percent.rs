//! The C export of the constant `Contracts::CodeHashLockupDepositPercent`.

use core::ptr::NonNull;

use c::slice;
use c::status::Status;
use runtime_interface::constants::contracts::code_hash_lockup_deposit_percent;
use runtime_interface::registry::sp_arithmetic::per_things::perbill::Perbill;

use crate::status;

/// Writes the constant `Contracts::CodeHashLockupDepositPercent` to `output_value`.
///
/// # Safety
///
/// `output_value`, when not null, is valid for a write of one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_constant_contracts_code_hash_lockup_deposit_percent_decode(
    output_value: Option<NonNull<Perbill>>,
) -> Status {
    // SAFETY: the caller guarantees the output pointer.
    status::from_result(unsafe { write_value(output_value) })
}

/// Admits `output_value` and writes the decoded constant.
///
/// # Safety
///
/// `output_value`, when not null, is valid for a write of one value.
unsafe fn write_value(output_value: Option<NonNull<Perbill>>) -> Result<(), Status> {
    let Ok(output_value) = slice::aligned(output_value) else {
        return Err(Status::InvalidArgument);
    };
    // SAFETY: the pointer is admitted, and the caller guarantees the write.
    unsafe { output_value.write(code_hash_lockup_deposit_percent::VALUE) };
    Ok(())
}
