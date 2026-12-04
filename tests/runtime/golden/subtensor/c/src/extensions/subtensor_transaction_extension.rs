//! The C encoder of `SubtensorTransactionExtension`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::extensions::subtensor_transaction_extension;

use crate::{extensions, status};

/// Encodes the values of `SubtensorTransactionExtension` and reports both lengths. Returns the
/// lengths on insufficient capacity.
///
/// # Safety
///
/// Each non-null output is writable for its length, each non-null length pointer is writable
/// for one `usize`, and no other access takes place during the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_extension_subtensor_transaction_extension_encode(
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
            subtensor_transaction_extension::IMPLICIT,
        )
    })
}
