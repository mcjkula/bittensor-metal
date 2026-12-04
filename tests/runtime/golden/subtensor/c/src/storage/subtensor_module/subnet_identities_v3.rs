//! The C storage interface of `SubtensorModule::SubnetIdentitiesV3`.

use core::ptr::NonNull;

use c::range::{self, Extent, Separated};
use c::slice::{self, MutSlice, Slice};
use c::status::Status;
use runtime_interface::storage::subtensor_module::subnet_identities_v3::{self, Key};

use crate::results::pallet_subtensor_pallet_subnet_identity_v3_view::View;
use crate::{results, status, storage};

/// Decodes `SubtensorModule::SubnetIdentitiesV3`.
///
/// # Safety
/// - A non-null destination is aligned and writable for one view.
/// - The input stays readable and unwritten for all uses of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_subnet_identities_v3_decode(
    encoded: Slice,
    output: Option<NonNull<View>>,
) -> Status {
    // SAFETY: the caller guarantees the pointers under the export contract.
    status::from_result(unsafe { decode_output(encoded, output) })
}

/// Admits the destination and decodes the view.
///
/// # Safety
///
/// The caller guarantees the pointers under the export contract.
unsafe fn decode_output(encoded: Slice, output: Option<NonNull<View>>) -> Result<(), Status> {
    // SAFETY: the caller lends initialized bytes for all uses of the view.
    let input = unsafe { encoded.bytes() }.map_err(Status::extent)?;
    let Ok(output) = slice::aligned(output) else { return Err(Status::InvalidArgument) };
    let _: Separated = range::admit([Extent::pointee(Some(output))], [encoded.extent()])
        .map_err(Status::ranges)?;
    let value = subnet_identities_v3::decode(input).map_err(results::status)?;
    let view = View::from(&value);
    // SAFETY: the admitted destination is writable and disjoint from the input.
    unsafe { output.write(view) };
    Ok(())
}
/// Writes the storage key of `SubtensorModule::SubnetIdentitiesV3` and reports its length.
///
/// # Safety
///
/// A non-null `key` has readable storage for one `Key`. When `output.len` is nonzero and its
/// pointer is non-null, the bytes are writable. A non-null `output_written` is valid for one
/// `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_subnet_identities_v3_encode(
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
            |key, target| subnet_identities_v3::encode_into(*key, target),
            subnet_identities_v3::KEY_BYTES,
            output,
            output_written,
        )
    }
}
