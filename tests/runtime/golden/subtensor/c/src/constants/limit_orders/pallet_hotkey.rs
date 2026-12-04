//! The C export of the constant `LimitOrders::PalletHotkey`.

use core::ptr::NonNull;

use c::slice;
use c::status::Status;
use runtime_interface::constants::limit_orders::pallet_hotkey;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;

use crate::status;

/// Writes the constant `LimitOrders::PalletHotkey` to `output_value`.
///
/// # Safety
///
/// `output_value`, when not null, is valid for a write of one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_constant_limit_orders_pallet_hotkey_decode(
    output_value: Option<NonNull<AccountId32>>,
) -> Status {
    // SAFETY: the caller guarantees the output pointer.
    status::from_result(unsafe { write_value(output_value) })
}

/// Admits `output_value` and writes the decoded constant.
///
/// # Safety
///
/// `output_value`, when not null, is valid for a write of one value.
unsafe fn write_value(output_value: Option<NonNull<AccountId32>>) -> Result<(), Status> {
    let Ok(output_value) = slice::aligned(output_value) else {
        return Err(Status::InvalidArgument);
    };
    // SAFETY: the pointer is admitted, and the caller guarantees the write.
    unsafe { output_value.write(pallet_hotkey::VALUE) };
    Ok(())
}
