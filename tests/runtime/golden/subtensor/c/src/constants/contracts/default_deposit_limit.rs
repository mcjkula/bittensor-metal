//! The C export of the constant `Contracts::DefaultDepositLimit`.

use core::ptr::NonNull;

use c::slice;
use c::status::Status;
use runtime_interface::constants::contracts::default_deposit_limit;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

use crate::status;

/// Writes the constant `Contracts::DefaultDepositLimit` to `output_value`.
///
/// # Safety
///
/// `output_value`, when not null, is valid for a write of one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_constant_contracts_default_deposit_limit_decode(
    output_value: Option<NonNull<TaoBalance>>,
) -> Status {
    // SAFETY: the caller guarantees the output pointer.
    status::from_result(unsafe { write_value(output_value) })
}

/// Admits `output_value` and writes the decoded constant.
///
/// # Safety
///
/// `output_value`, when not null, is valid for a write of one value.
unsafe fn write_value(output_value: Option<NonNull<TaoBalance>>) -> Result<(), Status> {
    let Ok(output_value) = slice::aligned(output_value) else {
        return Err(Status::InvalidArgument);
    };
    // SAFETY: the pointer is admitted, and the caller guarantees the write.
    unsafe { output_value.write(default_deposit_limit::VALUE) };
    Ok(())
}
