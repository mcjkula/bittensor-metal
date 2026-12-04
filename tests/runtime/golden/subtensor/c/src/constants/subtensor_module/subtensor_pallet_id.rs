//! The C export of the constant `SubtensorModule::SubtensorPalletId`.

use core::ptr::NonNull;

use c::slice;
use c::status::Status;
use runtime_interface::constants::subtensor_module::subtensor_pallet_id;
use runtime_interface::registry::frame_support::pallet_id::PalletId;

use crate::status;

/// Writes the constant `SubtensorModule::SubtensorPalletId` to `output_value`.
///
/// # Safety
///
/// `output_value`, when not null, is valid for a write of one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_constant_subtensor_module_subtensor_pallet_id_decode(
    output_value: Option<NonNull<PalletId>>,
) -> Status {
    // SAFETY: the caller guarantees the output pointer.
    status::from_result(unsafe { write_value(output_value) })
}

/// Admits `output_value` and writes the decoded constant.
///
/// # Safety
///
/// `output_value`, when not null, is valid for a write of one value.
unsafe fn write_value(output_value: Option<NonNull<PalletId>>) -> Result<(), Status> {
    let Ok(output_value) = slice::aligned(output_value) else {
        return Err(Status::InvalidArgument);
    };
    // SAFETY: the pointer is admitted, and the caller guarantees the write.
    unsafe { output_value.write(subtensor_pallet_id::VALUE) };
    Ok(())
}
