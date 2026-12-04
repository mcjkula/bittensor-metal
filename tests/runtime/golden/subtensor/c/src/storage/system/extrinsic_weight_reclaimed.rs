//! The C storage interface of `System::ExtrinsicWeightReclaimed`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::storage::system::extrinsic_weight_reclaimed;

use crate::results::sp_weights_weight_v2_weight_fields::Weight;
use crate::{decode, status, storage};

/// Writes the decoded value of `System::ExtrinsicWeightReclaimed`.
///
/// # Safety
///
/// The non-null input is readable for its length and stays stable. The non-null destination is
/// writable for one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_system_extrinsic_weight_reclaimed_decode(
    encoded: Slice,
    output_value: Option<NonNull<Weight>>,
) -> Status {
    // SAFETY: the caller guarantees the pointers under the export contract.
    status::from_result(unsafe { decode_output(encoded, output_value) })
}

/// Admits the destination and decodes the record.
///
/// # Safety
///
/// The caller lends the input and writable destination.
unsafe fn decode_output(
    encoded: Slice,
    output_value: Option<NonNull<Weight>>,
) -> Result<(), Status> {
    // SAFETY: the caller lends the input and the writable destination.
    unsafe {
        decode::read_layout(encoded, output_value, |input| {
            extrinsic_weight_reclaimed::decode(input).map(Weight::from)
        })
    }
}
/// Writes the storage key of `System::ExtrinsicWeightReclaimed` and reports its length.
///
/// # Safety
///
/// When `output.len` is nonzero and its pointer is non-null, the referenced bytes are writable.
/// A non-null `output_written` is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_system_extrinsic_weight_reclaimed_encode(
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees both destinations for this call.
    status::from_result(unsafe {
        storage::write_key(
            extrinsic_weight_reclaimed::encode_into,
            extrinsic_weight_reclaimed::KEY.len(),
            output,
            output_written,
        )
    })
}
