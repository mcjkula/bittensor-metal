//! The C export of the constant `Grandpa::MaxSetIdSessionEntries`.

use core::ptr::NonNull;

use c::slice;
use c::status::Status;
use runtime_interface::constants::grandpa::max_set_id_session_entries;

use crate::status;

/// Writes the constant `Grandpa::MaxSetIdSessionEntries` to `output_value`.
///
/// # Safety
///
/// `output_value`, when not null, is valid for a write of one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_constant_grandpa_max_set_id_session_entries_decode(
    output_value: Option<NonNull<u64>>,
) -> Status {
    // SAFETY: the caller guarantees the output pointer.
    status::from_result(unsafe { write_value(output_value) })
}

/// Admits `output_value` and writes the decoded constant.
///
/// # Safety
///
/// `output_value`, when not null, is valid for a write of one value.
unsafe fn write_value(output_value: Option<NonNull<u64>>) -> Result<(), Status> {
    let output_value = slice::unaligned(output_value).map_err(Status::pointer)?;
    // SAFETY: the pointer is admitted, and the caller guarantees the write.
    unsafe { output_value.write_unaligned(max_set_id_session_entries::VALUE) };
    Ok(())
}
