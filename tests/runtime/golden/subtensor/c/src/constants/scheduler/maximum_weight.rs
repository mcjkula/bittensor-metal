//! The compact result of `Scheduler::MaximumWeight`.

use core::ptr::NonNull;

use c::slice;
use c::status::Status;
use runtime_interface::constants::scheduler::maximum_weight;

use crate::results::sp_weights_weight_v2_weight_fields::Weight;
use crate::status;

/// Writes the decoded value of `Scheduler::MaximumWeight`.
///
/// # Safety
///
/// The non-null destination is writable for one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_constant_scheduler_maximum_weight_decode(
    output_value: Option<NonNull<Weight>>,
) -> Status {
    // SAFETY: the caller guarantees the pointers under the export contract.
    status::from_result(unsafe { write_constant(output_value) })
}

/// Admits the destination and writes the constant.
///
/// # Safety
///
/// The non-null destination is writable for one value.
unsafe fn write_constant(output_value: Option<NonNull<Weight>>) -> Result<(), Status> {
    let Ok(output_value) = slice::aligned(output_value) else {
        return Err(Status::InvalidArgument);
    };
    // SAFETY: the admitted destination is writable for the decoded value.
    unsafe { output_value.write(Weight::from(maximum_weight::VALUE)) };
    Ok(())
}
