//! The C storage interface of `Drand::BeaconConfig`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::storage::drand::beacon_config;

use crate::registry::pallet_drand::beacon_configuration::BeaconConfigurationRecord;
use crate::{decode, status, storage};

/// Decodes the SCALE result of `Drand::BeaconConfig`.
///
/// # Safety
///
/// The non-null, nonempty input is readable and stable. The non-null destination is writable
/// for one result. The input remains readable and unwritten through every use of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_drand_beacon_config_decode(
    encoded: Slice,
    output_value: Option<NonNull<BeaconConfigurationRecord>>,
) -> Status {
    // SAFETY: the caller lends the bytes and the writable result.
    status::from_result(unsafe { decode_output(encoded, output_value) })
}

/// Admits the destination and decodes the result.
///
/// # Safety
///
/// The caller lends the bytes and writable result.
unsafe fn decode_output(
    encoded: Slice,
    output_value: Option<NonNull<BeaconConfigurationRecord>>,
) -> Result<(), Status> {
    // SAFETY: the caller lends the bytes and the writable result.
    unsafe {
        decode::read_layout(encoded, output_value, |input| {
            beacon_config::decode(input).map(BeaconConfigurationRecord::from)
        })
    }
}
/// Writes the storage key of `Drand::BeaconConfig` and reports its length.
///
/// # Safety
///
/// When `output.len` is nonzero and its pointer is non-null, the referenced bytes are writable.
/// A non-null `output_written` is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_drand_beacon_config_encode(
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees both destinations for this call.
    status::from_result(unsafe {
        storage::write_key(
            beacon_config::encode_into,
            beacon_config::KEY.len(),
            output,
            output_written,
        )
    })
}
