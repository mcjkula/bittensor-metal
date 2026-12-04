//! The C storage interface of `SubtensorModule::GammaDeposits`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::storage::subtensor_module::gamma_deposits::{self, Key};

use crate::results::pallet_subtensor_pallet_gamma_deposit::GammaDeposit;
use crate::{decode, status, storage};

/// Decodes the SCALE result of `SubtensorModule::GammaDeposits`.
///
/// # Safety
///
/// The non-null, nonempty input must be readable and stable. The non-null destination must be
/// writable for one result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_gamma_deposits_decode(
    encoded: Slice,
    output_value: Option<NonNull<GammaDeposit>>,
) -> Status {
    // SAFETY: the caller lends the input and writable destination.
    status::from_result(unsafe { decode_output(encoded, output_value) })
}

/// Admits the destination and decodes the record.
///
/// # Safety
///
/// The caller lends the input and writable destination.
unsafe fn decode_output(
    encoded: Slice,
    output_value: Option<NonNull<GammaDeposit>>,
) -> Result<(), Status> {
    // SAFETY: the caller lends the input and writable destination.
    unsafe {
        decode::read_layout(encoded, output_value, |input| {
            gamma_deposits::decode(input).map(GammaDeposit::from)
        })
    }
}
/// Writes the storage key of `SubtensorModule::GammaDeposits` and reports its length.
///
/// # Safety
///
/// A non-null `key` has readable storage for one `Key`. When `output.len` is nonzero and its
/// pointer is non-null, the bytes are writable. A non-null `output_written` is valid for one
/// `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_gamma_deposits_encode(
    key: Option<NonNull<Key>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller lends the key and the two destinations.
    status::from_result(unsafe { encode_key(key, output, output_written) })
}

/// Admits the key and outputs, then writes the encoded storage key.
///
/// # Safety
///
/// The caller lends the key and both destinations.
unsafe fn encode_key(
    key: Option<NonNull<Key>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    // SAFETY: the caller lends the key and the two destinations.
    unsafe {
        storage::write_map_key(
            key,
            gamma_deposits::encode_into,
            gamma_deposits::KEY_BYTES,
            output,
            output_written,
        )
    }
}
