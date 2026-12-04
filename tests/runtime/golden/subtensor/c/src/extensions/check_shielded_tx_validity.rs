//! The C encoder of `CheckShieldedTxValidity`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::extensions::check_shielded_tx_validity;

use crate::{extensions, status};

/// Encodes the values of `CheckShieldedTxValidity` and reports both lengths. Returns the
/// lengths on insufficient capacity.
///
/// # Safety
///
/// Each non-null output is writable for its length, each non-null length pointer is writable
/// for one `usize`, and no other access takes place during the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_extension_check_shielded_tx_validity_encode(
    output_value: MutSlice,
    output_value_written: Option<NonNull<usize>>,
    output_implicit: MutSlice,
    output_implicit_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller lends the outputs and lengths under the function contract.
    status::from_result(unsafe {
        extensions::encode_empty(
            &[output_value, output_implicit],
            [output_value_written, output_implicit_written],
            check_shielded_tx_validity::IMPLICIT,
        )
    })
}
