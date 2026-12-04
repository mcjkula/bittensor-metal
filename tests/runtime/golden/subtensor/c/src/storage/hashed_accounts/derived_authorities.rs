//! The C storage interface of `HashedAccounts::DerivedAuthorities`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::storage::hashed_accounts::derived_authorities::{self, Key};

use crate::registry::pallet_hashed_accounts::mldsa::derived_authority_record::DerivedAuthorityRecordRecord;
use crate::{decode, status, storage};

/// Decodes the SCALE result of `HashedAccounts::DerivedAuthorities`.
///
/// # Safety
///
/// The non-null, nonempty input is readable and stable. The non-null destination is writable
/// for one result. The input remains readable and unwritten through every use of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_hashed_accounts_derived_authorities_decode(
    encoded: Slice,
    output_value: Option<NonNull<DerivedAuthorityRecordRecord>>,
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
    output_value: Option<NonNull<DerivedAuthorityRecordRecord>>,
) -> Result<(), Status> {
    // SAFETY: the caller lends the bytes and the writable result.
    unsafe {
        decode::read_layout(encoded, output_value, |input| {
            derived_authorities::decode(input).map(DerivedAuthorityRecordRecord::from)
        })
    }
}
/// Writes the storage key of `HashedAccounts::DerivedAuthorities` and reports its length.
///
/// # Safety
///
/// A non-null `key` has readable storage for one `Key`. When `output.len` is nonzero and its
/// pointer is non-null, the bytes are writable. A non-null `output_written` is valid for one
/// `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_hashed_accounts_derived_authorities_encode(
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
            derived_authorities::encode_into,
            derived_authorities::KEY_BYTES,
            output,
            output_written,
        )
    }
}
