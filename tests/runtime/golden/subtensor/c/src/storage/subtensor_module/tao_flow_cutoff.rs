//! The C storage interface of `SubtensorModule::TaoFlowCutoff`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::storage::subtensor_module::tao_flow_cutoff::{
    self, SubtensorModuleTaoFlowCutoff,
};

use crate::{decode, status, storage};

/// Writes the storage key of `SubtensorModule::TaoFlowCutoff` and reports its length.
///
/// # Safety
///
/// When `output.len` is nonzero and its pointer is non-null, the referenced bytes are writable.
/// A non-null `output_written` is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_tao_flow_cutoff_encode(
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees both destinations for this call.
    status::from_result(unsafe {
        storage::write_key(
            tao_flow_cutoff::encode_into,
            tao_flow_cutoff::KEY.len(),
            output,
            output_written,
        )
    })
}
/// Decodes the stored value of `SubtensorModule::TaoFlowCutoff`.
///
/// # Safety
///
/// When `encoded.len` is nonzero and its pointer is non-null, the referenced bytes are readable
/// and remain unwritten throughout the call. A non-null `output_value` is valid for a write of
/// one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_tao_flow_cutoff_decode(
    encoded: Slice,
    output_value: Option<NonNull<SubtensorModuleTaoFlowCutoff>>,
) -> Status {
    // SAFETY: the caller guarantees the encoded bytes and each destination.
    status::from_result(unsafe {
        decode::read_layout(encoded, output_value, tao_flow_cutoff::decode)
    })
}
