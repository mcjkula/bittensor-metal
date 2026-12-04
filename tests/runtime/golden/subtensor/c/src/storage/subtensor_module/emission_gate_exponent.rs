//! The C storage interface of `SubtensorModule::EmissionGateExponent`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::registry::substrate_fixed::fixed_u128::FixedU128;
use runtime_interface::storage::subtensor_module::emission_gate_exponent;

use crate::{decode, status, storage};

/// Writes the storage key of `SubtensorModule::EmissionGateExponent` and reports its length.
///
/// # Safety
///
/// When `output.len` is nonzero and its pointer is non-null, the referenced bytes are writable.
/// A non-null `output_written` is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_emission_gate_exponent_encode(
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees both destinations for this call.
    status::from_result(unsafe {
        storage::write_key(
            emission_gate_exponent::encode_into,
            emission_gate_exponent::KEY.len(),
            output,
            output_written,
        )
    })
}
/// Decodes the stored value of `SubtensorModule::EmissionGateExponent`.
///
/// # Safety
///
/// When `encoded.len` is nonzero and its pointer is non-null, the referenced bytes are readable
/// and remain unwritten throughout the call. A non-null `output_value` is valid for a write of
/// one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_emission_gate_exponent_decode(
    encoded: Slice,
    output_value: Option<NonNull<FixedU128>>,
) -> Status {
    // SAFETY: the caller guarantees the encoded bytes and each destination.
    status::from_result(unsafe {
        decode::read_layout(encoded, output_value, emission_gate_exponent::decode)
    })
}
