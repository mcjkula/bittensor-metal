//! The C export of the constant `SubtensorModule::InitialRAORecycledForRegistration`.

use core::ptr::NonNull;

use c::slice;
use c::status::Status;
use runtime_interface::constants::subtensor_module::initial_rao_recycled_for_registration;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

use crate::status;

/// Writes the constant `SubtensorModule::InitialRAORecycledForRegistration` to `output_value`.
///
/// # Safety
///
/// `output_value`, when not null, is valid for a write of one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_constant_subtensor_module_initial_rao_recycled_for_registration_decode(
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
    unsafe { output_value.write(initial_rao_recycled_for_registration::VALUE) };
    Ok(())
}
