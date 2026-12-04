//! The C storage interface of `HashedAccounts::MlDsaAccounts`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::storage::hashed_accounts::ml_dsa_accounts::{self, Key};

use crate::registry::pallet_hashed_accounts::mldsa::ml_dsa_account_record::MlDsaAccountRecordRecord;
use crate::{decode, status, storage};

/// Writes the storage key of `HashedAccounts::MlDsaAccounts` and reports its length.
///
/// # Safety
///
/// A non-null `key` has readable storage for one `Key`. When `output.len` is nonzero and its
/// pointer is non-null, the bytes are writable. A non-null `output_written` is valid for one
/// `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_hashed_accounts_ml_dsa_accounts_encode(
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
            ml_dsa_accounts::encode_into,
            ml_dsa_accounts::KEY_BYTES,
            output,
            output_written,
        )
    }
}
/// Decodes the stored value of `HashedAccounts::MlDsaAccounts`.
///
/// # Safety
///
/// When `encoded.len` is nonzero and its pointer is non-null, the referenced bytes are readable
/// and remain unwritten throughout the call. A non-null `output_value` is valid for a write of
/// one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_hashed_accounts_ml_dsa_accounts_decode(
    encoded: Slice,
    output_value: Option<NonNull<MlDsaAccountRecordRecord>>,
) -> Status {
    // SAFETY: the caller guarantees the encoded bytes and each destination.
    status::from_result(unsafe { decode_output(encoded, output_value) })
}

/// Admits the destination and decodes the value.
///
/// # Safety
///
/// The caller guarantees the encoded bytes and destination.
unsafe fn decode_output(
    encoded: Slice,
    output_value: Option<NonNull<MlDsaAccountRecordRecord>>,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees the encoded bytes and destination.
    unsafe {
        decode::read_layout(encoded, output_value, |input| {
            ml_dsa_accounts::decode(input).map(MlDsaAccountRecordRecord::from)
        })
    }
}
