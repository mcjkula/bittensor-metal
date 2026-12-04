//! The C export of the constant `SafeMode::ExtendDepositAmount`.

use core::ptr::NonNull;

use c::slice;
use c::status::Status;
use runtime_interface::constants::safe_mode::extend_deposit_amount;

use crate::registry::subtensor_runtime_common::currency::tao_balance::OptionalTaoBalance;
use crate::status;

/// Writes the constant `SafeMode::ExtendDepositAmount` to `output_value`.
///
/// # Safety
///
/// `output_value`, when not null, is valid for a write of one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_constant_safe_mode_extend_deposit_amount_decode(
    output_value: Option<NonNull<OptionalTaoBalance>>,
) -> Status {
    // SAFETY: the caller guarantees the output pointer.
    status::from_result(unsafe { write_value(output_value) })
}

/// Admits `output_value` and writes the decoded constant.
///
/// # Safety
///
/// `output_value`, when not null, is valid for a write of one value.
unsafe fn write_value(output_value: Option<NonNull<OptionalTaoBalance>>) -> Result<(), Status> {
    let Ok(output_value) = slice::aligned(output_value) else {
        return Err(Status::InvalidArgument);
    };
    // SAFETY: the pointer is admitted, and the caller guarantees the write.
    unsafe { output_value.write(OptionalTaoBalance::from(extend_deposit_amount::VALUE)) };
    Ok(())
}
