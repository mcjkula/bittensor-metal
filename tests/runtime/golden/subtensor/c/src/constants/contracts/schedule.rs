//! The C export of the constant `Contracts::Schedule`.

use core::ptr::NonNull;

use c::slice;
use c::status::Status;
use runtime_interface::constants::contracts::schedule;

use crate::registry::pallet_contracts::schedule::ScheduleRecord;
use crate::status;

/// Writes the constant `Contracts::Schedule` to `output_value`.
///
/// # Safety
///
/// `output_value`, when not null, is valid for a write of one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_constant_contracts_schedule_decode(
    output_value: Option<NonNull<ScheduleRecord>>,
) -> Status {
    // SAFETY: the caller guarantees the output pointer.
    status::from_result(unsafe { write_value(output_value) })
}

/// Admits `output_value` and writes the decoded constant.
///
/// # Safety
///
/// `output_value`, when not null, is valid for a write of one value.
unsafe fn write_value(output_value: Option<NonNull<ScheduleRecord>>) -> Result<(), Status> {
    let Ok(output_value) = slice::aligned(output_value) else {
        return Err(Status::InvalidArgument);
    };
    // SAFETY: the pointer is admitted, and the caller guarantees the write.
    unsafe { output_value.write(ScheduleRecord::from(schedule::VALUE)) };
    Ok(())
}
