//! The C export of the constant `SubtensorModule::InitialDissolveNetworkScheduleDuration`.

use core::ptr::NonNull;

use c::slice;
use c::status::Status;
use runtime_interface::constants::subtensor_module::initial_dissolve_network_schedule_duration;

use crate::status;

/// Writes the constant `SubtensorModule::InitialDissolveNetworkScheduleDuration` to
/// `output_value`.
///
/// # Safety
///
/// `output_value`, when not null, is valid for a write of one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_constant_subtensor_module_initial_dissolve_network_schedule_duration_decode(
    output_value: Option<NonNull<u32>>,
) -> Status {
    // SAFETY: the caller guarantees the output pointer.
    status::from_result(unsafe { write_value(output_value) })
}

/// Admits `output_value` and writes the decoded constant.
///
/// # Safety
///
/// `output_value`, when not null, is valid for a write of one value.
unsafe fn write_value(output_value: Option<NonNull<u32>>) -> Result<(), Status> {
    let output_value = slice::unaligned(output_value).map_err(Status::pointer)?;
    // SAFETY: the pointer is admitted, and the caller guarantees the write.
    unsafe { output_value.write_unaligned(initial_dissolve_network_schedule_duration::VALUE) };
    Ok(())
}
