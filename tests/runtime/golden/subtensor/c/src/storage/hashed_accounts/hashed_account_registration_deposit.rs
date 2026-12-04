//! The C storage interface of `HashedAccounts::HashedAccountRegistrationDeposit`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use runtime_interface::storage::hashed_accounts::hashed_account_registration_deposit;

use crate::{decode, status, storage};

/// Writes the storage key of `HashedAccounts::HashedAccountRegistrationDeposit` and reports its
/// length.
///
/// # Safety
///
/// When `output.len` is nonzero and its pointer is non-null, the referenced bytes are writable.
/// A non-null `output_written` is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_hashed_accounts_hashed_account_registration_deposit_encode(
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees both destinations for this call.
    status::from_result(unsafe {
        storage::write_key(
            hashed_account_registration_deposit::encode_into,
            hashed_account_registration_deposit::KEY.len(),
            output,
            output_written,
        )
    })
}
/// Decodes the stored value of `HashedAccounts::HashedAccountRegistrationDeposit`.
///
/// # Safety
///
/// When `encoded.len` is nonzero and its pointer is non-null, the referenced bytes are readable
/// and remain unwritten throughout the call. A non-null `output_value` is valid for a write of
/// one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_hashed_accounts_hashed_account_registration_deposit_decode(
    encoded: Slice,
    output_value: Option<NonNull<TaoBalance>>,
) -> Status {
    // SAFETY: the caller guarantees the encoded bytes and each destination.
    status::from_result(unsafe {
        decode::read_layout(encoded, output_value, hashed_account_registration_deposit::decode)
    })
}
