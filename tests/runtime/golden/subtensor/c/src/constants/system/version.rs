//! The C decoder of `System::Version`.

use core::ptr::NonNull;

use c::slice;
use c::status::Status;
use runtime_interface::constants::system::version;

use crate::results::sp_version_runtime_version_view::View;
use crate::{results, status};

/// Decodes `System::Version`.
///
/// # Safety
/// - A non-null destination is aligned and writable for one view.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_constant_system_version_decode(
    output: Option<NonNull<View>>,
) -> Status {
    // SAFETY: the caller guarantees the pointers under the export contract.
    status::from_result(unsafe { decode_output(output) })
}

/// Admits the destination and decodes the view.
///
/// # Safety
///
/// The caller guarantees the pointers under the export contract.
unsafe fn decode_output(output: Option<NonNull<View>>) -> Result<(), Status> {
    let Ok(output) = slice::aligned(output) else { return Err(Status::InvalidArgument) };
    let value = version::decode().map_err(results::status)?;
    let view = View::from(&value);
    // SAFETY: the admitted destination is writable and disjoint from the input.
    unsafe { output.write(view) };
    Ok(())
}
