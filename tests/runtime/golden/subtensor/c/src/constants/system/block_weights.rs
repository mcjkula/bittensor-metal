//! The C export of `System::BlockWeights`.

use core::ptr::NonNull;

use c::slice;
use c::status::Status;
use runtime_interface::constants::system::block_weights;

use crate::results::frame_system_limits_block_weights::FrameSystemLimitsBlockWeights;
use crate::status;

/// Writes the decoded value of `System::BlockWeights`.
///
/// # Safety
///
/// The non-null destination is writable for one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_constant_system_block_weights_decode(
    output_value: Option<NonNull<FrameSystemLimitsBlockWeights>>,
) -> Status {
    // SAFETY: the caller guarantees the pointers under the export contract.
    status::from_result(unsafe { write_constant(output_value) })
}

/// Admits the destination and writes the constant.
///
/// # Safety
///
/// The non-null destination is writable for one value.
unsafe fn write_constant(
    output_value: Option<NonNull<FrameSystemLimitsBlockWeights>>,
) -> Result<(), Status> {
    let Ok(output_value) = slice::aligned(output_value) else {
        return Err(Status::InvalidArgument);
    };
    // SAFETY: the admitted destination is writable for the constant.
    unsafe { output_value.write(FrameSystemLimitsBlockWeights::from(block_weights::VALUE)) };
    Ok(())
}
